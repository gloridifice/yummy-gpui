#![cfg(feature = "ui-tests")]
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, ParentElement, Pixels, Point, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions,
    base::dock::{DockLayout, PanelInfo, PanelState},
    div, point, px, size,
    test::TestWindowExt,
};
use yummy_gpui::{DockStyle, DockTab, Pane, TabbedWorkspace, theme};

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<TabbedWorkspace>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
        cx.set_reduce_motion(true);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(800.), px(400.)),
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| {
                let tab = |key, cx: &mut App| {
                    DockTab::new(
                        cx.new(|cx| {
                            Pane::new(key, cx.focus_handle(), move |_, _| {
                                div().size_full().child(key)
                            })
                        }),
                        key,
                    )
                };
                let left =
                    DockTab::group([tab("Alpha", cx), tab("Beta", cx), tab("Gamma", cx)], cx);
                let right = DockTab::group(
                    [
                        tab("Delta", cx)
                            .movable(false)
                            .closable(false)
                            .splittable(false),
                        tab("Echo", cx),
                    ],
                    cx,
                );
                let layout = DockLayout::h_split()
                    .child(left, Some(px(400.)))
                    .child(right, Some(px(400.)));
                cx.new(|cx| TabbedWorkspace::new("test", layout, window, cx))
            },
        )
        .unwrap()
    })
}

fn position(window: &Window, label: &str) -> Point<Pixels> {
    let tab = (0..5usize)
        .flat_map(|i| window.find_all(i))
        .find(|t| t.label() == Some(label))
        .unwrap_or_else(|| panic!("missing tab {label}"));
    let b = tab.bounds();
    point(b.left() + px(14.), b.center().y)
}

fn groups(state: &PanelState) -> Vec<Vec<&str>> {
    if matches!(state.info, PanelInfo::Tabs { .. }) {
        vec![
            state
                .children
                .iter()
                .map(|p| p.panel_name.as_str())
                .collect(),
        ]
    } else {
        state.children.iter().flat_map(groups).collect()
    }
}

#[gpui_kit::test]
fn default_folder_tabs_activate_immediately_and_settle_without_moving_neighbours(
    cx: &mut TestAppContext,
) {
    let (handle, ws) = open(cx);
    cx.update_window(handle, |_, w, cx| {
        cx.set_reduce_motion(false);
        w.render_frame(cx);
        let rest = position(w, "Beta");
        let neighbour = position(w, "Gamma");
        ws.update(cx, |ws, cx| ws.show("Beta", w, cx));
        w.render_frame(cx);
        assert_eq!(
            ws.read(cx).snapshot(cx).center.children[0]
                .info
                .active_index(),
            Some(1)
        );
        let start = position(w, "Beta");
        cx.background_executor()
            .advance_clock(std::time::Duration::from_millis(45));
        w.render_frame(cx);
        let mid = position(w, "Beta");
        assert!(
            start.y > mid.y && mid.y > rest.y,
            "{start:?} → {mid:?} → {rest:?}"
        );
        assert_eq!(position(w, "Gamma"), neighbour);
        cx.background_executor()
            .advance_clock(std::time::Duration::from_millis(200));
        w.render_frame(cx);
        assert_eq!(position(w, "Beta"), rest);
        cx.set_reduce_motion(true);
        ws.update(cx, |ws, cx| ws.show("Gamma", w, cx));
        w.render_frame(cx);
        assert_eq!(position(w, "Gamma"), neighbour);
    })
    .unwrap();
}

#[gpui_kit::test]
fn switching_styles_preserves_layout_and_seam_drops(cx: &mut TestAppContext) {
    let (handle, ws) = open(cx);
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        let initial = ws.read(cx).snapshot(cx);
        for style in [
            DockStyle::Inset,
            DockStyle::Underline,
            DockStyle::Folder,
            DockStyle::Classic,
        ] {
            ws.update(cx, |ws, _| ws.set_style(style, w));
            w.render_frame(cx);
            assert_eq!(ws.read(cx).snapshot(cx), initial);
            w.drag(position(w, "Beta"), point(px(400.), px(170.)), cx);
            let split = ws.read(cx).snapshot(cx);
            assert_eq!(
                groups(&split.center),
                [vec!["Alpha", "Gamma"], vec!["Beta"], vec!["Delta", "Echo"]],
                "{style:?}"
            );
            w.render_frame(cx);
            w.drag(position(w, "Beta"), point(px(620.), px(190.)), cx);
            assert_eq!(
                groups(&ws.read(cx).snapshot(cx).center),
                [vec!["Alpha", "Gamma"], vec!["Delta", "Echo", "Beta"]]
            );
            ws.update(cx, |ws, cx| ws.reset(w, cx));
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn drag_inserts_at_the_visible_boundary_and_restores_selection(cx: &mut TestAppContext) {
    let (handle, ws) = open(cx);
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        w.drag(position(w, "Alpha"), position(w, "Gamma"), cx);
        assert_eq!(
            groups(&ws.read(cx).snapshot(cx).center)[0],
            ["Beta", "Alpha", "Gamma"]
        );
        w.render_frame(cx);
        w.drag(position(w, "Gamma"), position(w, "Echo"), cx);
        let saved = ws.read(cx).snapshot(cx);
        assert_eq!(
            groups(&saved.center),
            [vec!["Beta", "Alpha"], vec!["Delta", "Gamma", "Echo"]]
        );
        assert_eq!(saved.center.children[1].info.active_index(), Some(1));
        ws.update(cx, |ws, cx| ws.reset(w, cx));
        assert_eq!(
            groups(&ws.read(cx).snapshot(cx).center)[0],
            ["Alpha", "Beta", "Gamma"]
        );
        let json = serde_json::to_string(&saved).unwrap();
        ws.update(cx, |ws, cx| {
            assert!(ws.restore(&serde_json::from_str(&json).unwrap(), w, cx))
        });
        assert_eq!(ws.read(cx).snapshot(cx), saved);
    })
    .unwrap();
}
