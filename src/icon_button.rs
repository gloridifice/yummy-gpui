use crate::chrome::{CONTROL_GAP, Density, LABEL_SIZE};
use gpui_kit::{
    component::{ActiveTheme, Disableable, Icon, Selectable, Sizable, button::Button},
    *,
};
use std::time::{Duration, Instant};

/// Hover feedback, independent of the application's icon names and assets.
#[derive(Clone, Copy, PartialEq)]
pub enum IconMotion {
    None,
    Pulse,
    Up,
    Down,
    Rotate,
}

/// A compact command with GPUI button behavior. Only its glyph moves; the
/// accessible name remains available when the label is hidden.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    glyph: Icon,
    motion: IconMotion,
    button: Button,
    label: SharedString,
    icon_only: bool,
    density: Density,
    disabled: bool,
}

impl IconButton {
    pub fn new(
        id: impl Into<ElementId>,
        glyph: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        let id = id.into();
        let label = label.into();
        Self {
            button: Button::new(id.clone()).accessibility_label(label.clone()),
            id,
            glyph: glyph.into(),
            label,
            motion: IconMotion::Pulse,
            density: Density::Compact,
            icon_only: false,
            disabled: false,
        }
    }

    pub fn icon_only(mut self, hide: bool) -> Self {
        self.icon_only = hide;
        self
    }
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
    pub fn motion(mut self, motion: IconMotion) -> Self {
        self.motion = motion;
        self
    }
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.map_button(|b| b.on_click(handler))
    }

    /// Configure the underlying variant, tooltip or action. Use `disabled` on
    /// the outer control to suppress both activation and animation.
    pub fn map_button(mut self, style: impl FnOnce(Button) -> Button) -> Self {
        self.button = style(self.button);
        self
    }
}

impl Selectable for IconButton {
    fn selected(self, selected: bool) -> Self {
        self.map_button(|b| b.selected(selected))
    }
    fn is_selected(&self) -> bool {
        self.button.is_selected()
    }
}

impl Disableable for IconButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.map_button(|button| button.disabled(disabled))
    }
}

const DURATION: Duration = Duration::from_millis(320);

#[cfg(target_os = "windows")]
pub fn sync_system_preference(cx: &mut App) {
    const GET_CLIENT_AREA_ANIMATION: u32 = 0x1042;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, value: *mut i32, flags: u32) -> i32;
    }

    let mut animated = 1;
    // This SPI action writes a Win32 BOOL to the supplied address.
    if unsafe { SystemParametersInfoW(GET_CLIENT_AREA_ANIMATION, 0, &mut animated, 0) } != 0 {
        cx.set_reduce_motion(animated == 0);
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut pose = None;
        let probe = (self.motion != IconMotion::None && !cx.reduce_motion() && !self.disabled)
            .then(|| {
                // Updating this state invalidates only the enclosing cached view.
                let started = window.with_element_namespace("glyph-hover", |window| {
                    window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Instant>)
                });
                if let Some(elapsed) = started.read(cx).map(|at| at.elapsed())
                    && elapsed < DURATION
                {
                    let t = elapsed.as_secs_f32() / DURATION.as_secs_f32();
                    pose = Some(hover_transform(self.motion, t));
                    window.request_animation_frame();
                }
                // Observe the full button, including its label, without occluding clicks.
                div()
                    .id("glyph-hover-hitbox")
                    .absolute()
                    .inset_0()
                    .hover(|style| style)
                    .on_hover(move |hovered, _, cx| {
                        if *hovered && !cx.reduce_motion() && !cx.has_active_drag() {
                            started.update(cx, |started, cx| {
                                *started = Some(Instant::now());
                                cx.notify();
                            });
                        }
                    })
            });
        let selected = self.is_selected();
        let mut button = self.density.button(self.button, self.icon_only);
        if selected {
            button = button
                .bg(cx.theme().accent)
                .text_color(cx.theme().accent_foreground)
                .border_1()
                .border_color(cx.theme().input);
        }
        let glyph = self.glyph.with_size(self.density.glyph_size());
        let glyph = match pose {
            Some(pose) => glyph.transform(pose),
            None => glyph,
        };
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_shrink_0()
            .child(
                button.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(CONTROL_GAP)
                        .text_size(LABEL_SIZE)
                        .child(glyph)
                        .children((!self.icon_only).then_some(self.label)),
                ),
            )
            .children(probe)
    }
}

fn hover_transform(motion: IconMotion, progress: f32) -> Transformation {
    // Reach the accent pose early, then ease back to the original pixels.
    let phase = if progress < 0.28 {
        progress / 0.28
    } else {
        (1. - progress) / 0.72
    };
    let pulse = phase * phase * (3. - 2. * phase);
    let (scale, degrees, y) = match motion {
        IconMotion::Up => (1., 0., -2. * pulse),
        IconMotion::Down => (1., 0., 2. * pulse),
        IconMotion::Rotate => (1., -16. * pulse, 0.),
        IconMotion::Pulse => (1. + 0.13 * pulse, 0., 0.),
        IconMotion::None => (1., 0., 0.),
    };
    Transformation::scale(size(scale, scale))
        .with_rotation(radians(degrees.to_radians()))
        .with_translation(point(px(0.), px(y)))
}
