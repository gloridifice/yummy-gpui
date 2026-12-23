mod support;
use yummy_gpui::{
    CollapsiblePanel, Panel,
    kit::{
        component::{ActiveTheme, StyledExt, Theme, ThemeMode, button::Button},
        *,
    },
    theme,
};

#[derive(Default)]
struct Demo {
    light: bool,
    details: bool,
    count: usize,
}
impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_xl().font_medium().child("面板预览"))
                    .child(
                        Button::new("theme")
                            .label(if self.light {
                                "深色模式"
                            } else {
                                "浅色模式"
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.light = !view.light;
                                if view.light {
                                    Theme::change(ThemeMode::Light, None, cx);
                                } else {
                                    theme::install(cx);
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(
                Panel::new()
                    .child(div().font_medium().child("普通面板"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child("这里可以放文字、按钮和其他控件。"),
                    ),
            )
            .child(Panel::new().full_width(false).child("按内容宽度显示"))
            .child(
                CollapsiblePanel::new("counter")
                    .title("计数器")
                    .actions(Button::new("reset").label("重置").on_click(cx.listener(
                        |view, _, _, cx| {
                            view.count = 0;
                            cx.notify();
                        },
                    )))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(format!("当前数值：{}", self.count))
                            .child(Button::new("add").label("加一").on_click(cx.listener(
                                |view, _, _, cx| {
                                    view.count += 1;
                                    cx.notify();
                                },
                            ))),
                    )
                    .child(
                        CollapsiblePanel::new("nested")
                            .title("使用说明")
                            .default_open(false)
                            .child("点击右侧重置按钮不会收起面板。"),
                    ),
            )
            .child(
                CollapsiblePanel::new("details")
                    .title("详细信息")
                    .open(self.details)
                    .on_open_change(cx.listener(|view, next: &bool, _, cx| {
                        view.details = *next;
                        cx.notify();
                    }))
                    .child("这个面板的展开状态由示例窗口管理。"),
            )
    }
}
fn main() {
    support::run("Yummy GPUI · Panel", 520., 620., |_, _| Demo::default());
}
