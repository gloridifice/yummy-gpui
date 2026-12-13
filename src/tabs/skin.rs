use super::*;
use crate::chrome::LABEL_SIZE;
use gpui_kit::{
    base::{
        ElementExt, ResizeHandleContext,
        motion::{Transition, transition},
    },
    component::{
        ActiveTheme, IconName, Sizable,
        button::{Button, ButtonVariants},
        menu::{DropdownMenu, PopupMenuItem},
        tab::{Tab, TabBar},
    },
    prelude::FluentBuilder,
};
use std::{cell::Cell, time::Duration};

pub(super) struct EditorSkin {
    skin: Rc<DockSkin>,
    area: WeakEntity<DockArea>,
    geometry: Rc<placement::Geometry>,
}

impl EditorSkin {
    pub fn new(
        skin: Rc<DockSkin>,
        area: WeakEntity<DockArea>,
        geometry: Rc<placement::Geometry>,
    ) -> Self {
        Self {
            skin,
            area,
            geometry,
        }
    }
}

impl DockAreaRenderer for EditorSkin {
    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        self.skin.render_split_handle(handle, window, cx)
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(Strip {
            area: self.area.clone(),
            geometry: self.geometry.clone(),
            scroll: ScrollHandle::new(),
            selected: Cell::new(None),
            overflow: Rc::new(Cell::new(false)),
        })
    }
}

struct Strip {
    area: WeakEntity<DockArea>,
    geometry: Rc<placement::Geometry>,
    scroll: ScrollHandle,
    selected: Cell<Option<(PanelId, usize)>>,
    overflow: Rc<Cell<bool>>,
}

fn label(title: SharedString) -> Div {
    div()
        .text_size(LABEL_SIZE)
        .font_weight(FontWeight::NORMAL)
        .whitespace_nowrap()
        .child(title)
}

impl TabGroupRenderer for Strip {
    fn frame(&self, group: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let geometry = self.geometry.clone();
        let node = group.node();
        let scroll = self.scroll.clone();
        div()
            .id(("dock-group", node.as_u64()))
            .relative()
            .bg(cx.theme().sidebar)
            .p(geometry.style.get().gap() / 2. + px(1.))
            .on_prepaint(move |bounds, _, _| geometry.record(node, bounds, scroll))
    }

    fn render_tab_bar(
        &self,
        group: &TabGroupContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let style = self.geometry.style.get();
        let active = group.active_ix();
        let selection = group.active_panel().map(|p| (p.panel_id(cx), active));
        if self.selected.replace(selection) != selection {
            self.scroll.scroll_to_item(active);
        }
        let mut titles = Vec::new();
        let mut bar = TabBar::new("dock-tabs")
            .map(|bar| match style {
                DockStyle::Classic => bar.small(),
                DockStyle::Inset => bar.segmented().bg(cx.theme().tab_bar).rounded_none(),
                DockStyle::Underline => bar.underline().small().px(px(12.)).bg(cx.theme().tab_bar),
                DockStyle::Folder => bar.folder(),
            })
            .track_scroll(&self.scroll)
            .selected_index(active)
            .on_click({
                let group = group.clone();
                move |ix, window, cx| group.select_tab(*ix, window, cx)
            });
        for (ix, panel) in group.panels().iter().enumerate() {
            let pane = panel.view().downcast::<Pane>().unwrap();
            let options = pane.read(cx).tab.as_ref().unwrap();
            let title = options.title.clone();
            let movable = options.movable;
            titles.push(title.clone());
            let id = panel.panel_id(cx);
            // Animate the native folder shape, not the scroll slot or the pane.
            // Key by panel identity so reordering never transfers an animation.
            let focus = if style == DockStyle::Folder {
                transition(
                    (("folder", id.as_u64()), "focus"),
                    if ix == active { 1_f32 } else { 0. },
                    Transition::new(Duration::from_millis(180)),
                    window,
                    cx,
                )
            } else {
                0.
            };
            let tab = Tab::new()
                .when(style == DockStyle::Folder && ix == active, |tab| {
                    tab.top(px(4.) * (1. - focus)).opacity(0.75 + 0.25 * focus)
                })
                .group("dock-tab")
                .aria_label(title.clone())
                .child(label(title.clone()))
                .when(group.is_panel_closable(id, cx), |tab| {
                    let group = group.clone();
                    let close = Button::new(("close-tab", id.as_u64()))
                        .icon(IconName::Close)
                        .accessibility_label(format!("Close {title}"))
                        .xsmall()
                        .ghost()
                        .tab_stop(false)
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            group.close(id, window, cx);
                        });
                    // Reserve the hit target so hovering never shifts the next label.
                    tab.suffix(
                        div()
                            .flex()
                            .items_center()
                            .when(
                                matches!(style, DockStyle::Classic | DockStyle::Inset),
                                |d| d.mr_1().ml(-px(8.)),
                            )
                            .when(style != DockStyle::Classic && active != ix, |d| {
                                d.opacity(focus).group_hover("dock-tab", |s| s.opacity(1.))
                            })
                            .child(close),
                    )
                })
                .when(movable && group.is_draggable(), |tab| {
                    let area = self.area.clone();
                    let geometry = self.geometry.clone();
                    tab.on_drag(TabDrag, move |_, _, window, cx| {
                        cx.stop_propagation();
                        let source = window.window_handle();
                        let cancel = cx.intercept_keystrokes(move |event, window, cx| {
                            if event.keystroke.key == "escape"
                                && window.window_handle() == source
                                && cx.stop_active_drag(window)
                            {
                                cx.stop_propagation();
                            }
                        });
                        cx.new(|_| Preview {
                            id,
                            title: title.clone(),
                            area: area.clone(),
                            geometry: geometry.clone(),
                            _cancel: cancel,
                        })
                    })
                });
            bar = bar.child(tab);
        }
        // TabBar's built-in overflow menu reads string labels, while these
        // labels use an explicit editor font size rather than a rem preset.
        const MENU: Pixels = px(24.);
        let show_menu = self.overflow.get() && titles.len() > 1;
        if show_menu {
            let group = group.clone();
            bar = bar.suffix(
                Button::new("all-tabs")
                    .xsmall()
                    .ghost()
                    .w(MENU)
                    .dropdown_caret(true)
                    .accessibility_label("Tabs")
                    .dropdown_menu(move |mut menu, _, _| {
                        for (i, title) in titles.iter().enumerate() {
                            let group = group.clone();
                            menu = menu.item(
                                PopupMenuItem::new(title.clone())
                                    .checked(i == active)
                                    .on_click(move |_, window, cx| group.select_tab(i, window, cx)),
                            );
                        }
                        menu.scrollable(true)
                    }),
            );
        }
        let scroll = self.scroll.clone();
        let overflow = self.overflow.clone();
        let view = window.current_view();
        div()
            .w_full()
            .flex_shrink_0()
            .child(bar)
            .on_prepaint(move |_, window, _| {
                // Exclude the menu's own width, otherwise it keeps itself visible.
                let needed = scroll.max_offset().x > if show_menu { MENU } else { px(0.) };
                if overflow.replace(needed) != needed {
                    window.on_next_frame(move |_, cx| cx.notify(view));
                }
            })
            .into_any_element()
    }
}

// A distinct payload keeps base's unrestricted content-drop path from
// bypassing per-pane permissions or processing a seam as a second drop.
struct TabDrag;
struct Preview {
    id: PanelId,
    title: SharedString,
    area: WeakEntity<DockArea>,
    geometry: Rc<placement::Geometry>,
    _cancel: Subscription,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.id;
        let area = self.area.clone();
        let geometry = self.geometry.clone();
        div()
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| {
                        let Some(area) = area.upgrade() else { return };
                        // Kit's resize bands occlude parent drop hitboxes. Listen
                        // only while this drag preview is painted, even at a seam.
                        let dock = area.clone();
                        let hit = geometry.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if phase != DispatchPhase::Capture
                                || event.button != MouseButton::Left
                                || !cx.has_active_drag()
                            {
                                return;
                            }
                            let Some((target, _)) =
                                hit.resolve(dock.read(cx), id, event.position, cx)
                            else {
                                return;
                            };
                            cx.stop_active_drag(window);
                            let pane = pane_for(dock.read(cx), id);
                            dock.update(cx, |dock, cx| dock.move_panel(id, target, window, cx));
                            pane.focus_handle(cx).focus(window, cx);
                            cx.stop_propagation();
                        });
                        let Some((_, bounds)) =
                            geometry.resolve(area.read(cx), id, window.mouse_position(), cx)
                        else {
                            return;
                        };
                        let color = cx.theme().drag_border;
                        if bounds.size.width.min(bounds.size.height) <= geometry.style.get().gap() {
                            window.paint_quad(fill(bounds, color));
                        } else {
                            window.paint_quad(quad(
                                bounds,
                                px(4.),
                                color.opacity(0.18),
                                px(1.),
                                color,
                                BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .mt(px(24.))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().popover)
                    .text_color(cx.theme().foreground)
                    .child(label(self.title.clone())),
            )
    }
}
