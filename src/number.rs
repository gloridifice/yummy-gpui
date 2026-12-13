use gpui_kit::{
    component::{
        ActiveTheme, Sizable,
        input::{InputEvent, InputState, NumberInput},
    },
    *,
};
use std::rc::Rc;
/// Inclusive limits and stepping for an inspector value.
#[derive(Clone, Copy, PartialEq)]
pub struct NumberSpec {
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    decimals: usize,
}

impl NumberSpec {
    /// Display two decimals by default. Bounds must be finite and ordered;
    /// the step must be positive and finite.
    pub const fn new(label: &'static str, min: f64, max: f64, step: f64) -> Self {
        assert!(min.is_finite() && max.is_finite() && min <= max);
        assert!(step.is_finite() && step > 0.);
        Self {
            label,
            min,
            max,
            step,
            decimals: 2,
        }
    }

    /// Zero decimal places restricts input, bounds and step to whole numbers.
    pub const fn decimals(mut self, places: u8) -> Self {
        if places == 0 {
            assert!(self.min % 1. == 0. && self.max % 1. == 0. && self.step % 1. == 0.);
        }
        self.decimals = places as usize;
        self
    }

    pub fn label(self) -> &'static str {
        self.label
    }

    fn display(self, value: f64) -> String {
        format!("{:.*}", self.decimals, value)
    }

    fn parse(self, text: &str) -> Option<f64> {
        let n = text.trim().parse::<f64>().ok()?;
        ((self.min..=self.max).contains(&n) && (self.decimals != 0 || n.fract() == 0.)).then_some(n)
    }
}

// Returning false rejects a draft change; the displayed value goes back to the model's value.
type CommitNumber = Rc<dyn Fn(f64, &mut App) -> bool>;

/// Retained draft for a form with an explicit Apply button. Hold the entity
/// in the form and read `draft` on submission. For live editing use `NumberEdit`.
pub struct NumericField {
    input: Entity<InputState>,
    spec: NumberSpec,
    synced: f64,
    commit: Option<CommitNumber>,
    drag: Option<(Pixels, f64)>,
}

impl NumericField {
    pub fn new(spec: NumberSpec, value: f64, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::create(spec, value, None, window, cx)
    }

    fn create(
        spec: NumberSpec,
        value: f64,
        commit: Option<CommitNumber>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(spec.display(value))
                .step(spec.step)
        });
        if commit.is_some() {
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if this.drag.is_none()
                    && matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                {
                    this.commit_draft(window, cx);
                }
            })
            .detach();
        }
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active()
                && let Some((_, start)) = this.drag.take()
            {
                this.set_text(start, window, cx);
                cx.notify();
            }
        })
        .detach();
        Self {
            input,
            spec,
            synced: value,
            commit,
            drag: None,
        }
    }

    /// Invalid or out-of-range input has no draft value. Formatting a stored
    /// value must not reduce its precision when the form is applied unchanged.
    pub fn draft(&self, cx: &App) -> Option<f64> {
        let text = self.input.read(cx).value();
        if text == self.spec.display(self.synced)
            && (self.spec.min..=self.spec.max).contains(&self.synced)
            && (self.spec.decimals != 0 || self.synced.fract() == 0.)
        {
            Some(self.synced)
        } else {
            self.spec.parse(&text)
        }
    }

    fn set_text(&self, value: f64, window: &mut Window, cx: &mut App) {
        let text = self.spec.display(value);
        if self.input.read(cx).value() != text {
            self.input
                .update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }

    fn commit_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(commit) = &self.commit
            && let Some(value) = self.draft(cx)
            && value != self.synced
            && commit(value, cx)
        {
            self.synced = value;
        }
        self.set_text(self.synced, window, cx);
    }
}

impl Render for NumericField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let grip = div()
            .id("scrub")
            .flex()
            .items_center()
            .justify_center()
            .w(px(16.))
            .h_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .occlude()
            .text_color(cx.theme().muted_foreground)
            .text_xs()
            .tooltip(|window, cx| {
                gpui_kit::component::tooltip::Tooltip::new("左右拖动调整数值").build(window, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.drag = Some((event.position.x, this.draft(cx).unwrap_or(this.synced)));
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child("↔");
        let scrubbing = self.drag.is_some().then(|| {
            let motion = cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                if let Some((x, start)) = this.drag {
                    let steps = (f32::from(e.position.x - x) / 5.).trunc() as f64;
                    let value =
                        (start + steps * this.spec.step).clamp(this.spec.min, this.spec.max);
                    if steps != 0. || this.draft(cx) != Some(start) {
                        this.set_text(value, window, cx);
                    }
                }
            });
            let release = cx.listener(|this, _: &MouseUpEvent, window, cx| {
                if this.drag.take().is_some() {
                    if this.commit.is_some() {
                        this.commit_draft(window, cx);
                    }
                    cx.notify();
                }
            });
            canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    window.set_window_cursor_style(CursorStyle::ResizeLeftRight);
                    window.on_mouse_event(move |event, phase, window, cx| {
                        if phase.capture() {
                            motion(event, window, cx);
                        }
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase.capture() && event.button == MouseButton::Left {
                            release(event, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .inset_0()
        });
        div()
            .relative()
            .flex()
            .min_w_0()
            .w_full()
            .child(
                NumberInput::new(&self.input)
                    .small()
                    .stepper(false)
                    .suffix(grip)
                    .accessibility_label(self.spec.label)
                    .min_w_0()
                    .h(px(26.)),
            )
            .children(scrubbing)
    }
}

/// Controlled number with a keyed draft. Enter, blur and drag release request
/// a commit. Return false to restore the prior value; on acceptance update and
/// notify the owner. External changes cancel any in-progress drag.
#[derive(IntoElement)]
pub struct NumberEdit {
    id: ElementId,
    spec: NumberSpec,
    value: f64,
    commit: CommitNumber,
}

impl NumberEdit {
    pub fn new(
        id: impl Into<ElementId>,
        spec: NumberSpec,
        value: f64,
        commit: impl Fn(f64, &mut App) -> bool + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            spec,
            value,
            commit: Rc::new(commit),
        }
    }
}

impl RenderOnce for NumberEdit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = window.use_keyed_state(self.id, cx, |window, cx| {
            NumericField::create(self.spec, self.value, Some(self.commit.clone()), window, cx)
        });
        field.update(cx, |field, cx| {
            // Reusing the draft must not keep an old selection's callback alive.
            field.commit = Some(self.commit);
            if field.spec != self.spec {
                field.input.update(cx, |input, cx| {
                    input.set_step(Some(self.spec.step.into()), window, cx)
                });
            } else if field.synced.to_bits() == self.value.to_bits() {
                return;
            }
            field.spec = self.spec;
            field.synced = self.value;
            field.drag = None;
            field.set_text(self.value, window, cx);
            cx.notify();
        });
        field
    }
}
