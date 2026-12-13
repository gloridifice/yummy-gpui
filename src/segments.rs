use crate::chrome::LABEL_SIZE;
use gpui_kit::{
    base::{
        self,
        motion::{Transition, transition},
    },
    component::{ActiveTheme, Sizable, tab::TabBar},
    prelude::FluentBuilder,
    *,
};
use std::{rc::Rc, time::Duration};

const TRACK_HEIGHT: Pixels = px(32.);
const SEGMENT_PADDING: Pixels = px(10.);
const TRACK_INSET: Pixels = px(2.);

fn segment_label(label: SharedString) -> impl IntoElement {
    div().text_size(LABEL_SIZE).whitespace_nowrap().child(label)
}

/// Use the native tab strip for long choice lists, keeping scroll-to-reveal
/// and the checked overflow menu on narrow viewports.
pub fn scrolling_segments(id: impl Into<ElementId>, cx: &App) -> TabBar {
    TabBar::new(id)
        .segmented()
        .small()
        .h(TRACK_HEIGHT)
        .p(TRACK_INSET)
        .border_1()
        .border_color(cx.theme().border)
        .rounded(px(6.))
}

type Select = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A short, fixed-order set of choices. The owner supplies the selected index
/// each frame and handles activation. For dynamic lists use `scrolling_segments`.
#[derive(IntoElement)]
pub struct Segments<const N: usize> {
    id: ElementId,
    labels: [SharedString; N],
    selected: usize,
    select: Select,
}

impl<const N: usize> Segments<N> {
    pub fn new(
        id: impl Into<ElementId>,
        labels: [impl Into<SharedString>; N],
        selected: usize,
        select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            labels: labels.map(Into::into),
            selected,
            select: Rc::new(select),
        }
    }
}

impl<const N: usize> RenderOnce for Segments<N> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let stroke = theme.border;
        let selected_fill = theme.accent;
        let ink = theme.foreground;
        let muted = theme.muted_foreground;
        let ring = theme.ring;
        let track_fill = theme.tab_bar_segmented;
        let font = window.text_style().font();
        // GPUI snaps each flex width and gap before layout. Snap before summing
        // too, or the animated fill drifts from later tabs at fractional DPI.
        let inset = window.pixel_snap(TRACK_INSET);
        let widths = self.labels.each_ref().map(|label| {
            let run = TextRun {
                len: label.len(),
                font: font.clone(),
                color: ink,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window
                .text_system()
                .shape_line(label.clone(), LABEL_SIZE, &[run], None);
            window.pixel_snap(line.width().ceil() + SEGMENT_PADDING * 2.)
        });
        let mut track = div()
            .id(self.id.clone())
            .role(Role::TabList)
            .tab_group()
            .relative()
            .flex()
            .items_center()
            .self_start()
            .flex_shrink_0()
            .h(TRACK_HEIGHT)
            .p(inset)
            .gap(inset)
            .rounded(px(6.))
            .border_1()
            .border_color(stroke)
            .bg(track_fill);
        if let Some(&width) = widths.get(self.selected) {
            let left = widths[..self.selected]
                .iter()
                .fold(inset, |x, width| x + *width + inset);
            let motion = Transition::new(Duration::from_millis(250));
            let x = transition(
                (self.id.clone(), "segment-x"),
                left,
                motion.clone(),
                window,
                cx,
            );
            let w = transition((self.id, "segment-width"), width, motion, window, cx);
            track = track.child(
                div()
                    .absolute()
                    .left(x)
                    // Absolute offsets start inside the track border. The same
                    // inset as the flex row keeps the fill on its hit target.
                    .top(inset)
                    .bottom(inset)
                    .w(w)
                    .bg(selected_fill)
                    .border_1()
                    .border_color(stroke)
                    .rounded(px(4.)),
            );
        }
        track.children(self.labels.into_iter().zip(widths).enumerate().map(
            |(ix, (label, width))| {
                let selected = self.selected == ix;
                let select = self.select.clone();
                base::Button::new(ix)
                    .role(Role::Tab)
                    .accessibility_label(label.clone())
                    .aria_selected(selected)
                    .selected(selected)
                    .relative()
                    .w(width)
                    .h_full()
                    .px(SEGMENT_PADDING)
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .focus_visible(move |style| style.border_1().border_color(ring))
                    .text_color(if selected { ink } else { muted })
                    .when(!selected, |button| {
                        button.hover(move |style| style.bg(ink.opacity(0.06)).text_color(ink))
                    })
                    .on_click(move |_, window, cx| select(&ix, window, cx))
                    .child(segment_label(label))
            },
        ))
    }
}
