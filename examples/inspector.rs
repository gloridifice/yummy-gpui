//! Live edits and a separately applied draft in the same property inspector.
mod support;
use yummy_gpui::kit::component::{ActiveTheme, Sizable, button::Button};
use yummy_gpui::{NumberEdit, NumberSpec, NumericField, chrome, kit::*};

struct Shape {
    dimensions: [f64; 2],
    radius: f64,
    draft: Entity<NumericField>,
    invalid: bool,
}

impl Shape {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let spec = NumberSpec::new("圆角", 0., 20., 1.).decimals(0);
        Self {
            dimensions: [168., 96.],
            radius: 12.,
            invalid: false,
            draft: cx.new(|cx| NumericField::new(spec, 12., window, cx)),
        }
    }
}

impl Render for Shape {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [width, height] = self.dimensions;
        let dimension = |ix: usize, id: &'static str, label, max| {
            let owner = cx.weak_entity();
            let spec = NumberSpec::new(label, 40., max, 1.).decimals(0);
            let input = NumberEdit::new(id, spec, self.dimensions[ix], move |value, cx| {
                owner
                    .update(cx, |view, cx| {
                        view.dimensions[ix] = value;
                        cx.notify();
                    })
                    .is_ok()
            });
            chrome::property_row(label, input, cx)
        };
        let inspector = chrome::inspector("矩形属性", cx).child(
            chrome::inspector_body("shape-properties")
                .child(chrome::caption("拖动 ↔ 调整数值，或输入后按 Enter。", cx))
                .child(
                    chrome::block("尺寸 · px", cx)
                        .child(dimension(0, "width", "宽度", 240.))
                        .child(dimension(1, "height", "高度", 180.))
                        .child(chrome::metric(
                            "面积",
                            format!("{} px²", width * height),
                            cx,
                        )),
                )
                .child(
                    chrome::block("外观", cx)
                        .child(chrome::property_row("圆角", self.draft.clone(), cx))
                        .child(chrome::caption("圆角范围为 0–20 px。", cx))
                        .child(Button::new("apply").small().label("应用圆角").on_click(
                            cx.listener(|view, _, _, cx| {
                                let radius = view.draft.read(cx).draft(cx);
                                view.invalid = radius.is_none();
                                if let Some(radius) = radius {
                                    view.radius = radius;
                                }
                                cx.notify();
                            }),
                        ))
                        .children(self.invalid.then(|| {
                            div()
                                .text_xs()
                                .text_color(cx.theme().danger)
                                .child("请输入范围内的整数。")
                        })),
                ),
        );
        div()
            .size_full()
            .flex()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                div().flex_1().child(chrome::dock_frame(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .bg(cx.theme().background)
                        .child(
                            div()
                                .w(px(width as f32))
                                .h(px(height as f32))
                                .rounded(px(self.radius as f32))
                                .bg(cx.theme().primary),
                        )
                        .child(chrome::measure(format!("{width} × {height} px"), cx)),
                    cx,
                )),
            )
            .child(
                div()
                    .w_64()
                    .h_full()
                    .child(chrome::dock_frame(inspector, cx)),
            )
    }
}

fn main() {
    support::run("Yummy GPUI · 属性检查器", 640., 400., Shape::new);
}
