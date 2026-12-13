//! Controlled segments, command state, motion and an optional theme.
mod support;
use yummy_gpui::kit::component::{
    ActiveTheme, Disableable, IconName,
    button::ButtonVariants,
    theme::{Theme, ThemeMode},
};
use yummy_gpui::{Density, IconButton, IconMotion, Segments, chrome, kit::*, theme};

#[derive(Default)]
struct Counter {
    count: i32,
    step: usize,
    light: bool,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = [1, 5, 10][self.step];
        let adjust = |id, glyph, label, delta: i32, motion| {
            IconButton::new(id, glyph, label)
                .density(Density::Standard)
                .motion(motion)
                .disabled(!(0..=100).contains(&(self.count + delta)))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.count += delta;
                    cx.notify();
                }))
        };
        chrome::dock_surface(cx)
            .text_color(cx.theme().foreground)
            .child(
                chrome::region_header("计数器", cx).child(
                    IconButton::new(
                        "theme",
                        if self.light {
                            IconName::Moon
                        } else {
                            IconName::Sun
                        },
                        if self.light { "深色" } else { "浅色" },
                    )
                    .map_button(|b| b.ghost())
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
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(chrome::caption("步长", cx))
                            .child(Segments::new(
                                "step",
                                ["1", "5", "10"],
                                self.step,
                                cx.listener(|view, ix: &usize, _, cx| {
                                    view.step = *ix;
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(adjust(
                                "decrease",
                                IconName::Minus,
                                "减少",
                                -step,
                                IconMotion::Down,
                            ))
                            .child(
                                div()
                                    .w_20()
                                    .text_center()
                                    .text_3xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.count.to_string()),
                            )
                            .child(adjust(
                                "increase",
                                IconName::Plus,
                                "增加",
                                step,
                                IconMotion::Up,
                            )),
                    )
                    .child(
                        IconButton::new("reset", IconName::RotateCw, "归零")
                            .motion(IconMotion::Rotate)
                            .map_button(|b| b.ghost())
                            .disabled(self.count == 0)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.count = 0;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                chrome::status_bar(cx)
                    .child(chrome::caption(format!("范围 0–100 · 每次调整 {step}"), cx)),
            )
    }
}

fn main() {
    support::run("Yummy GPUI · 控件", 440., 300., |_, _| {
        Counter::default()
    });
}
