use crate::motion::SlidingHighlights;
use gpui_kit::{
    component::{ActiveTheme, Icon, Sizable},
    prelude::FluentBuilder,
    *,
};
use std::{cell::RefCell, rc::Rc, time::Instant};

const PAD: Pixels = px(6.);
const INSET: Pixels = px(10.);
const ICON: Pixels = px(15.);
const GAP: Pixels = px(10.);

#[derive(Default)]
struct ListState {
    rows: Vec<(SharedString, Option<SharedString>)>,
    opened: Option<Instant>,
    revision: usize,
    target: Option<(usize, Pixels, usize)>,
}

struct Metrics {
    label: Pixels,
    shortcut: Pixels,
    family: SharedString,
    row: Pixels,
}

pub struct PopupOption {
    label: SharedString,
    shortcut: Option<SharedString>,
    shortcut_view: Option<(Pixels, AnyElement)>,
    icon: Option<Icon>,
    danger: bool,
}

fn single_line(text: SharedString) -> SharedString {
    if text.contains(['\n', '\r']) {
        text.replace(['\n', '\r'], " ").into()
    } else {
        text
    }
}

impl PopupOption {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: single_line(label.into()),
            shortcut: None,
            shortcut_view: None,
            icon: None,
            danger: false,
        }
    }
    pub fn shortcut(mut self, text: impl Into<SharedString>) -> Self {
        let text = single_line(text.into());
        self.shortcut = (!text.is_empty()).then_some(text);
        self.shortcut_view = None;
        self
    }
    /// Replace the shortcut text with a measured element, retaining its label for list identity.
    pub fn shortcut_element(
        mut self,
        label: impl Into<SharedString>,
        width: Pixels,
        view: impl IntoElement,
    ) -> Self {
        self = self.shortcut(label);
        self.shortcut_view = Some((width, view.into_any_element()));
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

type Callback<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// Controlled overlay for a full-window parent. The host owns focus, keyboard
/// navigation, and dismissal. Row indices refer to the supplied options only.
#[derive(IntoElement)]
pub struct OptionsPopup {
    id: ElementId,
    rows: Vec<PopupOption>,
    anchor: Option<Point<Pixels>>,
    above: Option<Pixels>,
    highlighted: Option<usize>,
    opened: Option<Instant>,
    select: Option<Callback<usize>>,
    dismiss: Option<Callback<()>>,
    header: Option<(AnyElement, Size<Pixels>)>,
}

impl OptionsPopup {
    pub fn new(id: impl Into<ElementId>, rows: Vec<PopupOption>) -> Self {
        Self {
            id: id.into(),
            rows,
            anchor: None,
            above: None,
            highlighted: None,
            opened: None,
            select: None,
            dismiss: None,
            header: None,
        }
    }
    /// Open beside a point; without an anchor the popup is centered.
    pub fn at(mut self, anchor: Point<Pixels>) -> Self {
        self.anchor = Some(anchor);
        self.above = None;
        self
    }
    /// Prefer the top left of a trigger. Flip below it when space is limited.
    pub fn above(mut self, anchor: Point<Pixels>, trigger_height: Pixels) -> Self {
        self.anchor = Some(anchor);
        self.above = Some(trigger_height);
        self
    }
    pub fn highlighted(mut self, index: usize) -> Self {
        self.highlighted = Some(index);
        self
    }
    pub fn opened_at(mut self, time: Instant) -> Self {
        self.opened = Some(time);
        self
    }
    pub fn on_select(mut self, select: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(select));
        self
    }
    /// Capture outside clicks without moving focus to the popup.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(dismiss));
        self
    }
    pub fn header(mut self, content: impl IntoElement, preferred: Size<Pixels>) -> Self {
        self.header = Some((content.into_any_element(), preferred));
        self
    }

    fn bounds(&self, window: &Window, metrics: &Metrics) -> (Bounds<Pixels>, bool, Pixels) {
        let icons = self.rows.iter().any(|r| r.icon.is_some());
        let measure = |text: &SharedString, mono| {
            let mut run = window.text_style().to_run(text.len());
            if mono {
                run.font.family = metrics.family.clone();
            }
            window
                .text_system()
                .shape_line(
                    text.clone(),
                    if mono {
                        metrics.shortcut
                    } else {
                        metrics.label
                    },
                    &[run],
                    None,
                )
                .width()
                .ceil()
        };
        let labels = self
            .rows
            .iter()
            .map(|r| measure(&r.label, false))
            .max()
            .unwrap_or_default();
        let keys = self
            .rows
            .iter()
            .filter_map(|r| match &r.shortcut_view {
                Some((width, _)) => Some(*width),
                None => r.shortcut.as_ref().map(|s| measure(s, true)),
            })
            .max()
            .unwrap_or_default();
        let header = self
            .header
            .as_ref()
            .map(|(_, size)| *size)
            .unwrap_or_default();
        let columns = labels
            + INSET * 2.
            + if icons { ICON + GAP } else { px(0.) }
            + if keys > px(0.) { keys + GAP } else { px(0.) };
        let view = window.viewport_size();
        let width = (columns.max(header.width) + PAD * 2. + px(2.)).min(view.width);
        let mut height = (metrics.row * self.rows.len() as f32 + header.height + PAD * 2.)
            .min(px(430.))
            .min(view.height);
        let Some(anchor) = self.anchor else {
            return (
                Bounds::centered_at(
                    point(view.width * 0.5, view.height * 0.5),
                    size(width, height),
                ),
                icons,
                keys.min(width * 0.55),
            );
        };
        let x = anchor.x.clamp(px(0.), view.width - width);
        let gap = if self.above.is_some() { PAD } else { px(0.) };
        let above = (anchor.y - gap).clamp(px(0.), view.height);
        let top = (anchor.y + self.above.unwrap_or_default() + gap).max(px(0.));
        let below = (view.height - top).max(px(0.));
        let prefer_above = if self.above.is_some() {
            height <= above || above >= below
        } else {
            height > below && above > below
        };
        height = height.min(above.max(below).max(metrics.row + PAD * 2.));
        let y = if prefer_above { above - height } else { top }.clamp(px(0.), view.height - height);
        (
            Bounds::new(point(x, y), size(width, height)),
            icons,
            keys.min(width * 0.55),
        )
    }
}

impl RenderOnce for OptionsPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = window.rem_size() * (13. / 16.);
        let shortcut = cx.theme().mono_font_size;
        let metrics = Metrics {
            label,
            shortcut,
            family: cx.theme().mono_font_family.clone(),
            row: px(32.).max(label.max(shortcut) * 1.5 + px(6.)),
        };
        let (bounds, icons, keys) = self.bounds(window, &metrics);
        let state = window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| {
            (ScrollHandle::new(), RefCell::new(ListState::default()))
        });
        let (scroll, previous) = state.read(cx);
        let mut previous = previous.borrow_mut();
        if previous.opened != self.opened
            || !previous
                .rows
                .iter()
                .map(|(label, shortcut)| (label, shortcut))
                .eq(self.rows.iter().map(|row| (&row.label, &row.shortcut)))
        {
            previous.opened = self.opened;
            previous.rows = self
                .rows
                .iter()
                .map(|row| (row.label.clone(), row.shortcut.clone()))
                .collect();
            previous.revision = previous.revision.wrapping_add(1);
        }
        let revision = previous.revision;
        let target = self.highlighted.map(|i| (i, bounds.size.height, revision));
        if previous.target != target
            && let Some(index) = self.highlighted
        {
            scroll.scroll_to_item(index + usize::from(self.header.is_some()));
        }
        previous.target = target;
        let scroll = scroll.clone();
        let highlights = window.with_element_namespace(self.id.clone(), |window| {
            SlidingHighlights::new(("option-highlights", revision), self.highlighted, window)
        });
        let opacity = self
            .opened
            .filter(|_| !cx.reduce_motion())
            .map_or(1., |time| (time.elapsed().as_secs_f32() / 0.13).min(1.));
        if opacity < 1. {
            window.request_animation_frame();
        }
        let theme = cx.theme();
        let body = div()
            .id(self.id)
            .absolute()
            .left(bounds.origin.x)
            .top(bounds.origin.y)
            .w(bounds.size.width)
            .h(bounds.size.height)
            .flex()
            .flex_col()
            .p(PAD)
            .rounded(px(11.))
            .shadow_lg()
            .opacity(0.5 + 0.5 * opacity)
            .bg(theme.popover)
            .text_color(theme.foreground)
            .text_size(metrics.label)
            .occlude();
        let mut list = div()
            .id(("option-rows", revision))
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&scroll);
        if let Some((header, size)) = self.header {
            list = list.child(div().flex_shrink_0().h(size.height).child(header));
        }
        for (i, row) in self.rows.into_iter().enumerate() {
            let color = if row.danger {
                theme.danger
            } else {
                theme.foreground
            };
            let select = self.select.clone();
            list = list.child(
                highlights
                    .item(i, div().id(i))
                    .role(Role::Button)
                    .aria_label(row.label.clone())
                    .flex()
                    .items_center()
                    .h(metrics.row)
                    .flex_shrink_0()
                    .px(INSET)
                    .gap(GAP)
                    .rounded(px(7.))
                    .text_color(color)
                    .when_some(select, |el, select| {
                        el.cursor_pointer().on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            select(&i, w, cx);
                        })
                    })
                    .when(icons, |el| {
                        el.child(
                            div()
                                .size(ICON)
                                .flex_shrink_0()
                                .children(row.icon.map(|icon| icon.with_size(ICON))),
                        )
                    })
                    .child(div().min_w_0().flex_1().truncate().child(row.label))
                    .when(keys > px(0.), |el| {
                        el.child(
                            div()
                                .w(keys)
                                .flex_shrink_0()
                                .truncate()
                                .text_right()
                                .font_family(metrics.family.clone())
                                .text_size(metrics.shortcut)
                                .text_color(theme.muted_foreground)
                                .children(match row.shortcut_view {
                                    Some((_, view)) => Some(view),
                                    None => row.shortcut.map(IntoElement::into_any_element),
                                }),
                        )
                    }),
            );
        }
        let mut root = div().absolute().inset_0();
        if let Some(dismiss) = self.dismiss {
            let mut backdrop = div().absolute().inset_0().occlude();
            for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
                let dismiss = dismiss.clone();
                backdrop = backdrop.on_mouse_down(button, move |_, w, cx| {
                    cx.stop_propagation();
                    dismiss(&(), w, cx);
                });
            }
            root = root.child(backdrop);
        }
        root.child(
            body.child(highlights.paint(
                theme.secondary_active.opacity(0.6).into(),
                theme.secondary_hover.into(),
                px(7.),
                Some(scroll),
                true,
            ))
            .child(list),
        )
    }
}
