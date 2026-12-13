//! Free-layout editor docks. GPUI Kit owns the tree, selection and resizing;
//! this layer supplies the tab chrome, placement policy and retained inventory.
mod placement;
mod skin;

use crate::Pane;
use gpui_kit::{
    base::dock::{
        DockArea, DockAreaRenderer, DockAreaState, DockEvent, DockLayout, DockPlacement,
        InsertTarget, NodeId, PaneNode, PaneRef, PanelId, PanelInfo, PanelState, TabGroupContext,
        TabGroupRenderer,
    },
    component::dock::DockSkin,
    *,
};
use std::{collections::HashSet, rc::Rc};

/// Workspace-local chrome. Changing the style leaves the dock tree untouched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockStyle {
    Classic,
    Inset,
    Underline,
    #[default]
    Folder,
}

impl DockStyle {
    fn gap(self) -> Pixels {
        match self {
            Self::Inset | Self::Folder => px(6.),
            _ => crate::chrome::DOCK_GAP,
        }
    }

    fn radius(self) -> Pixels {
        match self {
            Self::Inset => px(8.),
            Self::Folder => px(9.),
            _ => crate::chrome::DOCK_RADIUS,
        }
    }
}

pub(crate) struct TabOptions {
    title: SharedString,
    movable: bool,
    pub(crate) closable: bool,
    splittable: bool,
}

/// One pane in a tabbed layout. The pane name is its stable, unique storage
/// key; the displayed title can be translated independently.
pub struct DockTab {
    pane: Entity<Pane>,
    options: TabOptions,
}

impl DockTab {
    pub fn new(pane: Entity<Pane>, title: impl Into<SharedString>) -> Self {
        Self {
            pane,
            options: TabOptions {
                title: title.into(),
                movable: true,
                closable: true,
                splittable: true,
            },
        }
    }

    pub fn movable(mut self, enabled: bool) -> Self {
        self.options.movable = enabled;
        self
    }

    pub fn closable(mut self, enabled: bool) -> Self {
        self.options.closable = enabled;
        self
    }

    /// Disable splitting this group at its edges and detaching this tab into
    /// a new group. Merging and insertion between siblings remain independent.
    pub fn splittable(mut self, enabled: bool) -> Self {
        self.options.splittable = enabled;
        self
    }

    /// A leaf for `DockLayout::h_split` / `v_split`. Use each pane once.
    pub fn group(tabs: impl IntoIterator<Item = Self>, cx: &mut App) -> DockLayout {
        tabs.into_iter().fold(DockLayout::tabs(), |layout, tab| {
            tab.pane.update(cx, |pane, _| pane.tab = Some(tab.options));
            layout.panel(tab.pane)
        })
    }
}

/// Retain this entity for the lifetime of the editor. Subscribe to
/// `DockEvent::LayoutChanged` and store `snapshot` in application settings.
pub struct TabbedWorkspace {
    area: Entity<DockArea>,
    panes: Vec<Entity<Pane>>,
    defaults: DockAreaState,
    geometry: Rc<placement::Geometry>,
}

impl EventEmitter<DockEvent> for TabbedWorkspace {}

impl TabbedWorkspace {
    /// `layout` must consist of `DockTab::group` leaves with unique pane names.
    pub fn new(
        id: impl Into<SharedString>,
        layout: DockLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let geometry = Rc::new(placement::Geometry::default());
        let area = cx.new(|cx| {
            let skin = DockSkin::new(cx);
            let renderer = skin::EditorSkin::new(skin.clone(), cx.weak_entity(), geometry.clone());
            cx.defer(move |cx| skin.set_split_divider_line_visible(false, cx));
            DockArea::new(id, Some(1), window, cx).with_renderer(Rc::new(renderer))
        });
        area.update(cx, |dock, cx| dock.set_center(layout, window, cx));
        let dock = area.read(cx);
        let mut keys = HashSet::new();
        let panes: Vec<_> = dock
            .layout(DockPlacement::Center)
            .unwrap()
            .panels()
            .map(|id| {
                let pane = pane_for(dock, id);
                let data = pane.read(cx);
                assert!(data.tab.is_some(), "use DockTab::group for each leaf");
                assert!(keys.insert(data.name), "duplicate pane key: {}", data.name);
                pane
            })
            .collect();
        assert!(
            !panes.is_empty(),
            "a tabbed workspace needs at least one pane"
        );
        let defaults = dock.dump(cx);
        cx.subscribe(&area, |_, _, event, cx| {
            if matches!(event, DockEvent::LayoutChanged) {
                cx.emit(DockEvent::LayoutChanged);
                cx.notify();
            }
        })
        .detach();
        Self {
            area,
            panes,
            defaults,
            geometry,
        }
    }

    pub fn style(&self) -> DockStyle {
        self.geometry.style.get()
    }

    /// Invalidate cached tab groups without reloading panels or emitting a layout edit.
    pub fn set_style(&mut self, style: DockStyle, window: &mut Window) {
        if self.geometry.style.replace(style) != style {
            window.refresh();
        }
    }

    pub fn snapshot(&self, cx: &App) -> DockAreaState {
        self.area.read(cx).dump(cx)
    }

    /// In registration order: stable key, display title and open state.
    pub fn tabs<'a>(
        &'a self,
        cx: &'a App,
    ) -> impl Iterator<Item = (&'static str, SharedString, bool)> + 'a {
        let area = self.area.read(cx);
        self.panes.iter().map(move |pane| {
            let open = area.panel(pane.entity_id().into()).is_some();
            let data = pane.read(cx);
            (data.name, data.tab.as_ref().unwrap().title.clone(), open)
        })
    }

    /// Reveal an open pane, or restore its original entity beside a surviving
    /// tab from its default group. If none survives, use the first group.
    pub fn show(&self, key: &str, window: &mut Window, cx: &mut App) {
        let Some(pane) = self.panes.iter().find(|p| p.read(cx).name == key) else {
            return;
        };
        let id = pane.entity_id().into();
        self.area.update(cx, |area, cx| {
            if area.panel(id).is_none() {
                let tree = area.layout(DockPlacement::Center).unwrap();
                let target = siblings(&self.defaults.center, key)
                    .iter()
                    .find_map(|sibling| {
                        let other = self
                            .panes
                            .iter()
                            .find(|p| p.read(cx).name == sibling.panel_name)?;
                        tree.find_panel_node(other.entity_id().into())
                    });
                area.add_panel(pane.clone(), DockPlacement::Center, None, window, cx);
                if let Some(node) = target {
                    area.move_panel(
                        id,
                        InsertTarget::Tabs {
                            node,
                            ix: None,
                            activate: true,
                        },
                        window,
                        cx,
                    );
                }
            }
            area.select_panel(id, window, cx);
        });
        pane.focus_handle(cx).focus(window, cx);
    }

    pub fn reset(&self, window: &mut Window, cx: &mut App) {
        self.restore(&self.defaults, window, cx);
    }

    /// Validate the complete saved tree before replacing the live layout.
    /// Unknown, duplicate or missing mandatory panes leave it untouched.
    pub fn restore(&self, state: &DockAreaState, window: &mut Window, cx: &mut App) -> bool {
        if state.version != self.defaults.version
            || state.left_dock.is_some()
            || state.right_dock.is_some()
            || state.bottom_dock.is_some()
        {
            return false;
        }
        let mut seen = HashSet::new();
        let Some(layout) = self.rebuild(&state.center, &mut seen, cx) else {
            return false;
        };
        if self.panes.iter().any(|pane| {
            let pane = pane.read(cx);
            !pane.tab.as_ref().unwrap().closable && !seen.contains(pane.name)
        }) {
            return false;
        }
        self.area
            .update(cx, |area, cx| area.set_center(layout, window, cx));
        true
    }

    fn rebuild(
        &self,
        state: &PanelState,
        seen: &mut HashSet<&'static str>,
        cx: &App,
    ) -> Option<DockLayout> {
        if state.children.is_empty() {
            return None;
        }
        match &state.info {
            PanelInfo::Stack { axis, sizes }
                if sizes.len() == state.children.len() && *axis <= 1 =>
            {
                let mut split = if *axis == 0 {
                    DockLayout::h_split()
                } else {
                    DockLayout::v_split()
                };
                for (child, &size) in state.children.iter().zip(sizes) {
                    if !f32::from(size).is_finite() || size < px(0.) {
                        return None;
                    }
                    split = split.child(
                        self.rebuild(child, seen, cx)?,
                        (size > px(0.)).then_some(size),
                    );
                }
                Some(split)
            }
            PanelInfo::Tabs { active_index } if *active_index < state.children.len() => {
                let mut tabs = DockLayout::tabs();
                for child in &state.children {
                    let pane = self
                        .panes
                        .iter()
                        .find(|p| p.read(cx).name == child.panel_name)?;
                    if !matches!(child.info, PanelInfo::Panel(_))
                        || !child.children.is_empty()
                        || !seen.insert(pane.read(cx).name)
                    {
                        return None;
                    }
                    tabs = tabs.panel(pane.clone());
                }
                Some(tabs.active_index(*active_index))
            }
            _ => None,
        }
    }
}

fn pane_for(area: &DockArea, id: PanelId) -> Entity<Pane> {
    area.panel(id)
        .unwrap()
        .view()
        .downcast::<Pane>()
        .expect("expected a DockTab pane")
}

fn siblings<'a>(state: &'a PanelState, key: &str) -> &'a [PanelState] {
    if matches!(state.info, PanelInfo::Tabs { .. })
        && state.children.iter().any(|p| p.panel_name == key)
    {
        return &state.children;
    }
    state
        .children
        .iter()
        .map(|p| siblings(p, key))
        .find(|siblings| !siblings.is_empty())
        .unwrap_or_default()
}

impl Render for TabbedWorkspace {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let area = self.area.clone();
        let geometry = self.geometry.clone();
        div()
            .id("tabbed-workspace")
            .relative()
            .size_full()
            .overflow_hidden()
            .child(self.area.clone())
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| {
                        geometry.paint_frames(area.read(cx), window, cx);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }
}
