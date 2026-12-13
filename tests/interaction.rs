#![cfg(feature = "ui-tests")]

use gpui_kit::{
    AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions,
    component::{Disableable, IconName},
    div, px, size,
    test::{TestSupportExt, TestWindowExt},
};
use yummy_gpui::{IconButton, NumberEdit, NumberSpec, Segments};

#[derive(Default)]
struct Inspector {
    values: [f64; 2],
    selected: usize,
    commits: usize,
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let ix = self.selected;
        let spec = NumberSpec::new("Offset", 0., 10., 1.).decimals(0);
        div()
            .flex()
            .flex_col()
            .w_64()
            .gap_3()
            .child(Segments::new(
                "axis",
                ["X", "Y"],
                ix,
                cx.listener(|view, ix: &usize, _, cx| {
                    view.selected = *ix;
                    cx.notify();
                }),
            ))
            .child(div().id("field").test_support().child(NumberEdit::new(
                "offset",
                spec,
                self.values[ix],
                move |n, cx| {
                    owner
                        .update(cx, |view, cx| {
                            view.commits += 1;
                            if n == 7. {
                                return false;
                            }
                            view.values[ix] = n;
                            cx.notify();
                            true
                        })
                        .unwrap_or(false)
                },
            )))
            .child(
                IconButton::new("reset", IconName::RotateCw, "Reset")
                    .icon_only(true)
                    .disabled(self.values[ix] == 0.)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.values[ix] = 0.;
                        cx.notify();
                    })),
            )
    }
}

#[gpui_kit::test]
fn edits_follow_the_current_axis_and_rejected_drafts_roll_back(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, view) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(480.), px(320.)),
                ))),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Inspector::default()),
        )
        .unwrap()
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("reset").label(), Some("Reset"));
        assert_eq!(window.find("reset").disabled(), Some(true));
        window.within("axis").click(1usize, cx);
        assert_eq!(view.read(cx).selected, 1);
        window.click("field", cx);
        window.press("up", cx);
        window.press("enter", cx);
    })
    .unwrap();
    // InputEvent subscribers run after the window update returns.
    cx.update(|cx| assert_eq!(view.read(cx).values, [0., 1.]));
    for invalid in ["12", "2.5", "7"] {
        cx.update_window(handle, |_, window, cx| {
            window.press("secondary-a", cx);
            window.input(invalid, cx);
            window.press("enter", cx);
        })
        .unwrap();
        cx.update(|cx| assert_eq!(view.read(cx).values, [0., 1.]));
    }
    // Step from the restored value, not from the owner's rejected draft.
    cx.update_window(handle, |_, window, cx| {
        window.press("up", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(view.read(cx).values, [0., 2.]);
        assert_eq!(view.read(cx).commits, 3);
        window.click("reset", cx);
        assert_eq!(view.read(cx).values, [0., 0.]);
        assert_eq!(view.read(cx).commits, 3);
    })
    .unwrap();
}
