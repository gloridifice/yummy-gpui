use gpui_kit::{
    base::{AccordionTrigger, MotionReveal, spring},
    component::{ActiveTheme, Icon, IconName, Sizable, StyledExt},
    *,
};

#[derive(IntoElement, Default)]
pub struct Panel {
    style: StyleRefinement,
    children: Vec<AnyElement>,
    fit_content: bool,
}
impl Panel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fill the available width by default, or size to content when disabled.
    pub fn full_width(mut self, enabled: bool) -> Self {
        self.fit_content = !enabled;
        self
    }
}
impl Styled for Panel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
impl RenderOnce for Panel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let frame = if self.fit_content {
            div().self_start()
        } else {
            div().w_full()
        };
        frame
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(16.))
            .py(px(10.))
            .bg(t.tokens.button.background)
            .text_color(t.button_foreground)
            .border_1()
            .border_color(t.input)
            .rounded(t.radius)
            .refine_style(&self.style)
            .children(self.children)
    }
}

type Change = Box<dyn Fn(&bool, &mut Window, &mut App)>;

pub struct PanelTitleBuilder(ElementId);
impl PanelTitleBuilder {
    pub fn title(self, title: impl IntoElement) -> CollapsiblePanel {
        CollapsiblePanel {
            id: self.0,
            title: title.into_any_element(),
            actions: None,
            open: None,
            default_open: true,
            on_change: None,
            body: div().w_full().flex().flex_col().gap(px(8.)).pt(px(8.)),
            frame: Panel::new(),
        }
    }
}

#[derive(IntoElement)]
pub struct CollapsiblePanel {
    id: ElementId,
    title: AnyElement,
    actions: Option<AnyElement>,
    open: Option<bool>,
    default_open: bool,
    on_change: Option<Change>,
    body: Div,
    frame: Panel,
}
impl CollapsiblePanel {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> PanelTitleBuilder {
        PanelTitleBuilder(id.into())
    }
    pub fn full_width(mut self, enabled: bool) -> Self {
        self.frame = self.frame.full_width(enabled);
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    /// Controlled mode: the owner applies changes from `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
}
impl Styled for CollapsiblePanel {
    fn style(&mut self) -> &mut StyleRefinement {
        self.frame.style()
    }
}
impl ParentElement for CollapsiblePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}
impl RenderOnce for CollapsiblePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let (open, state) = match self.open {
            Some(open) => (open, None),
            None => {
                let state =
                    window.use_keyed_state((id.clone(), "expanded"), cx, |_, _| self.default_open);
                (*state.read(cx), Some(state))
            }
        };
        let progress = spring(
            (id.clone(), "progress"),
            if open { 1. } else { 0. },
            cx.theme().motion_tokens().spring_control,
            window,
            cx,
        )
        .clamp(0., 1.);
        let foreground = cx.theme().foreground;
        let trigger = AccordionTrigger::new((id.clone(), "toggle"))
            .open(open)
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .font_medium()
            .group("panel-trigger")
            .child(
                div()
                    .flex()
                    .flex_none()
                    .text_color(cx.theme().muted_foreground)
                    .group_hover("panel-trigger", move |s| s.text_color(foreground))
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .small()
                            .rotate(percentage(progress * 0.25)),
                    ),
            )
            .child(self.title)
            .on_change(move |next, _, window, cx| {
                if let Some(state) = &state {
                    state.update(cx, |value, cx| {
                        *value = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = &self.on_change {
                    handler(&next, window, cx);
                }
            });
        self.frame.child(
            div()
                .id(id.clone())
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(trigger)
                        .children(self.actions),
                )
                .child(MotionReveal::new(
                    (id, "body"),
                    progress,
                    self.body.into_any_element(),
                )),
        )
    }
}
