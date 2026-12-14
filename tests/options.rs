#![cfg(feature = "ui-tests")]

use gpui_kit::{
    AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    test::{TestSupportExt, TestWindowExt},
};
use yummy_gpui::{OptionsPopup, PopupOption};

#[derive(Default)]
struct Picker {
    choice: Option<usize>,
    dismissed: bool,
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = (0..40)
            .map(|i| PopupOption::new(format!("Item {i}")))
            .collect();
        div().id("workspace").test_support().size_full().child(
            OptionsPopup::new("choices", rows)
                .above(point(px(475.), px(300.)), px(20.))
                .highlighted(39)
                .on_select(cx.listener(|s, index: &usize, _, _| s.choice = Some(*index)))
                .on_dismiss(cx.listener(|s, _, _, _| s.dismissed = true)),
        )
    }
}

#[gpui_kit::test]
fn long_picker_reveals_highlight_above_trigger_at_window_edge(cx: &mut TestAppContext) {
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
            |_, cx| cx.new(|_| Picker::default()),
        )
        .unwrap()
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click_at("workspace", point(px(450.), px(275.)), cx);
        assert_eq!(view.read(cx).choice, Some(39));
        assert!(!view.read(cx).dismissed);
        window.click_at("workspace", point(px(475.), px(310.)), cx);
        assert!(view.read(cx).dismissed);
    })
    .unwrap();
}
