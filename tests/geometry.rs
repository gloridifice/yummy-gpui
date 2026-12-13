#![cfg(feature = "ui-tests")]

use gpui_kit::{
    AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions, base::dock::DockArea,
    component::ActiveTheme, div, px, size, test::TestWindowExt,
};
use yummy_gpui::{Pane, Segments, Workspace, theme};

struct Sample {
    dock: Entity<DockArea>,
    mode: usize,
}

impl Sample {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let side = Pane::observe("side", cx, |_, _, _| div().size_full());
        let main = Pane::observe("main", cx, |view, _, cx| {
            div().size_full().flex().child(Segments::new(
                "mode",
                ["A", "Longer"],
                view.mode,
                cx.listener(|view, ix: &usize, _, cx| {
                    view.mode = *ix;
                    cx.notify();
                }),
            ))
        });
        let dock = Workspace::new("editor", Pane::layout(main, cx))
            .left(Pane::layout(side, cx), px(160.))
            .build(window, cx);
        Self { dock, mode: 0 }
    }
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.dock.clone()
    }
}

fn open(cx: &mut TestAppContext) -> gpui_kit::AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
        cx.set_reduce_motion(true);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(600.), px(360.)),
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Sample::new(window, cx)),
        )
        .unwrap()
        .0
    })
}

#[gpui_kit::test]
fn selection_matches_button_and_has_even_end_insets(cx: &mut TestAppContext) {
    let handle = open(cx);
    for scale in [1., 1.25, 1.5, 2.] {
        cx.simulate_window_scale_factor_change(handle, scale);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for ix in [0usize, 1] {
                window.within("mode").click(ix, cx);
                let button = window.within("mode").find(ix).bounds().scale(scale);
                let quads = window.painted_quads();
                let selected = quads
                    .iter()
                    .find(|q| q.background == cx.theme().accent.into())
                    .expect("selected fill")
                    .bounds;
                let track = quads
                    .iter()
                    .filter(|q| {
                        q.background == cx.theme().tab_bar_segmented.into()
                            && q.bounds.size.width > selected.size.width
                    })
                    .min_by_key(|q| q.bounds.size.width.0 as i32)
                    .expect("track")
                    .bounds;
                assert_eq!(selected, button);
                let top = selected.top() - track.top();
                assert!(top.0 > 0.);
                assert_eq!(top, track.bottom() - selected.bottom());
                let edge = if ix == 0 {
                    selected.left() - track.left()
                } else {
                    track.right() - selected.right()
                };
                assert_eq!(top, edge);
            }
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn adjacent_docks_keep_separate_rounded_frames_after_resize(cx: &mut TestAppContext) {
    let handle = open(cx);
    for width in [600., 490.] {
        cx.simulate_window_resize(handle, size(px(width), px(360.)));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let mut frames: Vec<_> = window
                .painted_quads()
                .into_iter()
                .filter(|q| q.border_color == cx.theme().border && q.bounds.size.height.0 > 100.)
                .collect();
            // GPUI may emit multiple masked strips for the same rounded border.
            frames.sort_by_key(|q| q.bounds.left().0 as i32);
            frames.dedup_by_key(|q| q.bounds);
            assert_eq!(frames.len(), 2);
            for frame in &frames {
                let corners = frame.corner_radii;
                assert!(
                    [
                        corners.top_left,
                        corners.top_right,
                        corners.bottom_left,
                        corners.bottom_right
                    ]
                    .iter()
                    .all(|r| r.0 > 0.)
                );
            }
            let [left, right] = [frames[0].bounds, frames[1].bounds];
            assert_eq!(left.top(), right.top());
            assert_eq!(left.bottom(), right.bottom());
            assert!(right.left() > left.right());
        })
        .unwrap();
    }
}
