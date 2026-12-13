use crate::chrome::dock_frame;
use gpui_kit::{
    base::{
        PANEL_MIN_SIZE,
        dock::{self, DockArea, DockLayout, DockPlacement, PanelEvent},
    },
    component::dock::{DockSkin, Panel, panel_handle},
    *,
};

use std::rc::Rc;

type RenderPane = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// An independently invalidatable, rounded dock leaf with no built-in title bar.
/// Keep the entity in the owner; use `entity.clone().cached(style)` for hot paths.
pub struct Pane {
    pub(crate) name: &'static str,
    pub(crate) tab: Option<crate::tabs::TabOptions>,
    focus: FocusHandle,
    content: RenderPane,
    framed: bool,
}

impl Pane {
    /// A dock pane with a caller-provided focus target.
    pub fn new<E: IntoElement>(
        name: &'static str,
        focus: FocusHandle,
        render: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            name,
            focus,
            framed: true,
            tab: None,
            content: Box::new(move |window, cx| render(window, cx).into_any_element()),
        }
    }

    /// Skip the frame for a container whose children are themselves dock panes.
    pub fn unframed(mut self) -> Self {
        self.framed = false;
        self
    }

    /// Invalidate with the owner, but never keep it alive. For local updates
    /// notify just this pane's entity ID instead of notifying the whole owner.
    pub fn observe<T: 'static, E: IntoElement>(
        name: &'static str,
        cx: &mut Context<T>,
        render: impl Fn(&mut T, &mut Window, &mut Context<T>) -> E + 'static,
    ) -> Entity<Self> {
        let owner = cx.entity();
        cx.new(|cx| Self::observing(name, &owner, cx, render))
    }

    /// Like `observe`, but build the value inside `cx.new` to configure it
    /// before mounting (e.g. `unframed` for a cached toolbar inside a pane).
    pub fn observing<T: 'static, E: IntoElement>(
        name: &'static str,
        owner: &Entity<T>,
        cx: &mut Context<Self>,
        render: impl Fn(&mut T, &mut Window, &mut Context<T>) -> E + 'static,
    ) -> Self {
        cx.observe(owner, |_, _, cx| cx.notify()).detach();
        let owner = owner.downgrade();
        Self::new(name, cx.focus_handle(), move |window, cx| {
            owner
                .update(cx, |view, cx| render(view, window, cx).into_any_element())
                .unwrap_or_else(|_| div().into_any_element())
        })
    }

    /// Wrap a single pane for GPUI Kit's themed dock renderer.
    pub fn layout(pane: Entity<Self>, cx: &App) -> DockLayout {
        DockLayout::tabs().panel_view(panel_handle(pane), cx)
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = (self.content)(window, cx);
        if self.framed && self.tab.is_none() {
            dock_frame(content, cx).into_any_element()
        } else {
            content
        }
    }
}
impl EventEmitter<PanelEvent> for Pane {}
impl Focusable for Pane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl dock::Panel for Pane {
    fn panel_name(&self) -> &'static str {
        self.name
    }
    fn closable(&self, _: &App) -> bool {
        self.tab.as_ref().is_some_and(|tab| tab.closable)
    }
    fn zoomable(&self, _: &App) -> bool {
        false
    }
}
impl Panel for Pane {
    fn title_bar(&self, _: &App) -> bool {
        false
    }
}

/// Build a retained, resizable editor layout once, outside `render`. Sidebars
/// are locked in place. The optional bottom dock spans the full width. Subscribe
/// to `DockEvent::LayoutChanged` on the returned area for application persistence.
pub struct Workspace {
    id: SharedString,
    center: DockLayout,
    left: Option<(DockLayout, Pixels)>,
    right: Option<(DockLayout, Pixels)>,
    bottom: Option<(DockLayout, Pixels)>,
}

impl Workspace {
    pub fn new(id: impl Into<SharedString>, center: DockLayout) -> Self {
        Self {
            id: id.into(),
            center,
            left: None,
            right: None,
            bottom: None,
        }
    }

    pub fn left(mut self, layout: DockLayout, width: Pixels) -> Self {
        self.left = Some((layout, width));
        self
    }

    pub fn right(mut self, layout: DockLayout, width: Pixels) -> Self {
        self.right = Some((layout, width));
        self
    }

    pub fn bottom(mut self, layout: DockLayout, height: Pixels) -> Self {
        self.bottom = Some((layout, height));
        self
    }

    /// Restore saved widths proportionally, giving each sidebar at least the
    /// native minimum and reserving room for the main editor where possible.
    pub fn fit_sidebars(width: f32, reserve: f32, preferred: [f32; 2]) -> [f32; 2] {
        let min = f32::from(PANEL_MIN_SIZE);
        let extra = preferred.map(|width| {
            if width.is_finite() {
                (width - min).max(0.)
            } else {
                0.
            }
        });
        let available = (width - reserve - 2. * min).max(0.);
        let ratio = (available / (extra[0] + extra[1]).max(f32::EPSILON)).min(1.);
        extra.map(|width| min + width * ratio)
    }

    pub fn build(self, window: &mut Window, cx: &mut App) -> Entity<DockArea> {
        self.build_with_renderer(window, cx, |skin, _| skin)
    }

    /// Wrap the standard skin to customize a dock (e.g. retain a command bar
    /// while collapsed) without duplicating layout or resize handling.
    pub fn build_with_renderer(
        self,
        window: &mut Window,
        cx: &mut App,
        renderer: impl FnOnce(Rc<DockSkin>, &mut Context<DockArea>) -> Rc<dyn dock::DockAreaRenderer>,
    ) -> Entity<DockArea> {
        let area = cx.new(|cx| {
            let skin = DockSkin::new(cx);
            let renderer = renderer(skin.clone(), cx);
            // The setter notifies the dock, so it must run after construction.
            cx.defer(move |cx| skin.set_split_divider_line_visible(false, cx));
            DockArea::new(self.id, None, window, cx).with_renderer(renderer)
        });
        let mut layout = self.center;
        if self.left.is_some() || self.right.is_some() {
            let mut columns = DockLayout::h_split();
            let mut width = window.viewport_size().width;
            if let Some((left, size)) = self.left {
                columns = columns.child(left, Some(size));
                width -= size;
            }
            if let Some((_, size)) = &self.right {
                width -= *size;
            }
            columns = columns.child(layout, Some(width.max(PANEL_MIN_SIZE)));
            if let Some((right, size)) = self.right {
                columns = columns.child(right, Some(size));
            }
            layout = columns;
        }
        area.update(cx, |area, cx| {
            area.set_center(layout, window, cx);
            if let Some((bottom, height)) = self.bottom {
                area.set_dock(DockPlacement::Bottom, bottom, window, cx);
                area.set_dock_size(DockPlacement::Bottom, height, window, cx);
            }
            area.set_locked(true, window, cx);
        });
        area
    }
}
