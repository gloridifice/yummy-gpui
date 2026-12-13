use super::*;
use gpui_kit::{base::Placement, component::ActiveTheme};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
pub(super) struct Geometry {
    pub style: std::cell::Cell<DockStyle>,
    leaves: RefCell<HashMap<NodeId, Leaf>>,
}

struct Leaf {
    frame: Bounds<Pixels>,
    strip: ScrollHandle,
}

type Landing = (InsertTarget, Bounds<Pixels>);

impl Geometry {
    pub fn record(&self, node: NodeId, frame: Bounds<Pixels>, strip: ScrollHandle) {
        self.leaves.borrow_mut().insert(node, Leaf { frame, strip });
    }

    // Paint after full-bleed content: GPUI's rectangular overflow clip alone
    // cannot mask a tab or canvas that reaches the rounded corners.
    pub fn paint_frames(&self, area: &DockArea, window: &mut Window, cx: &App) {
        let tree = area.layout(DockPlacement::Center).unwrap();
        let gutter = self.style.get().gap() / 2.;
        let radius = self.style.get().radius();
        self.leaves.borrow_mut().retain(|node, leaf| {
            if tree.find_node(*node).is_none() {
                return false;
            }
            for (bounds, radius, width, color) in [
                (leaf.frame, radius + gutter, gutter, cx.theme().background),
                (leaf.frame.inset(gutter), radius, px(1.), cx.theme().border),
            ] {
                window.paint_quad(quad(
                    bounds,
                    radius,
                    transparent_black(),
                    width,
                    color,
                    BorderStyle::Solid,
                ));
            }
            true
        });
    }

    /// Use exactly the same hit test for the preview and the final drop. No
    /// tree edits occur on hover, so cancelling never needs an inverse edit.
    pub fn resolve(
        &self,
        area: &DockArea,
        id: PanelId,
        at: Point<Pixels>,
        cx: &App,
    ) -> Option<Landing> {
        if !area.bounds().contains(&at) {
            return None;
        }
        let tree = area.layout(DockPlacement::Center)?;
        let source = tree.find_panel_node(id)?;
        let pane = pane_for(area, id);
        let options = pane.read(cx).tab.as_ref()?;
        if !options.movable {
            return None;
        }
        let gap = self.style.get().gap();
        let leaves = self.leaves.borrow();
        let can_split = |node: &PaneNode| {
            if !options.splittable {
                return false;
            }
            match node.kind() {
                PaneRef::Split { .. } => true,
                PaneRef::Tabs { panels, .. } => {
                    (node.id() != source || panels.len() > 1)
                        && panels
                            .iter()
                            .all(|&p| pane_for(area, p).read(cx).tab.as_ref().unwrap().splittable)
                }
            }
        };
        let mut node = tree.root();
        // A seam belongs to the two neighbouring subtrees, not necessarily
        // the two leaf panes under the pointer (e.g. a column of two rows).
        while let PaneRef::Split { children, axis, .. } = node.kind() {
            let mut next = None;
            for (i, child) in children.iter().enumerate() {
                let mut frame: Option<Bounds<Pixels>> = None;
                child.walk(&mut |n| {
                    if let Some(leaf) = leaves.get(&n.id()) {
                        frame = Some(frame.map_or(leaf.frame, |b| b.union(&leaf.frame)));
                    }
                });
                let frame = frame?;
                if frame.contains(&at) {
                    next = Some(child);
                }
                if i == 0 {
                    continue;
                }
                let horizontal = axis == Axis::Horizontal;
                let delta = if horizontal {
                    at.x - frame.left()
                } else {
                    at.y - frame.top()
                };
                if delta.abs() > gap {
                    continue;
                }
                let mut line = frame;
                let (before, after) = if horizontal {
                    line.origin.x -= gap / 2.;
                    line.size.width = gap;
                    (Placement::Left, Placement::Right)
                } else {
                    line.origin.y -= gap / 2.;
                    line.size.height = gap;
                    (Placement::Top, Placement::Bottom)
                };
                for (target, edge) in [(child, before), (&children[i - 1], after)] {
                    if can_split(target) {
                        return Some(split(target.id(), edge, line));
                    }
                }
                return None;
            }
            node = next?;
        }
        let PaneRef::Tabs { panels, .. } = node.kind() else {
            return None;
        };
        let leaf = leaves.get(&node.id())?;
        let mut body = leaf.frame.inset(gap / 2. + px(1.));
        let strip = &leaf.strip;
        let top = strip.bounds().bottom();
        if at.y <= top {
            let x = at.x - strip.offset().x;
            let mut slot = panels.len();
            let mut line = strip.bounds();
            for i in 0..panels.len() {
                let bounds = strip.bounds_for_item(i)?;
                if x < bounds.center().x {
                    slot = i;
                    line.origin.x = bounds.left();
                    break;
                }
                line.origin.x = bounds.right();
            }
            line.origin.x = (line.origin.x + strip.offset().x - px(1.))
                .max(body.left())
                .min(body.right() - px(2.));
            line.size.width = px(2.);
            // Kit removes the source before applying the destination index.
            if let Some(old) = panels.iter().position(|&p| p == id) {
                slot -= usize::from(old < slot);
                if slot == old {
                    return None;
                }
            }
            return Some((
                InsertTarget::Tabs {
                    node: node.id(),
                    ix: Some(slot),
                    activate: true,
                },
                line,
            ));
        }
        body.size.height = body.bottom() - top;
        body.origin.y = top;
        let nearest = [
            (at.x - body.left(), Placement::Left),
            (body.right() - at.x, Placement::Right),
            (at.y - body.top(), Placement::Top),
            (body.bottom() - at.y, Placement::Bottom),
        ]
        .into_iter()
        .min_by_key(|(distance, _)| *distance)?;
        let (distance, edge) = nearest;
        let extent = if edge.axis() == Axis::Horizontal {
            body.size.width
        } else {
            body.size.height
        };
        if distance < (extent * 0.25).min(px(64.)) && can_split(node) {
            match edge {
                Placement::Left | Placement::Right => {
                    body.size.width /= 2.;
                    if edge == Placement::Right {
                        body.origin.x += body.size.width;
                    }
                }
                Placement::Top | Placement::Bottom => {
                    body.size.height /= 2.;
                    if edge == Placement::Bottom {
                        body.origin.y += body.size.height;
                    }
                }
            }
            return Some(split(node.id(), edge, body));
        }
        (source != node.id()).then_some((
            InsertTarget::Tabs {
                node: node.id(),
                ix: None,
                activate: true,
            },
            body,
        ))
    }
}

fn split(node: NodeId, placement: Placement, bounds: Bounds<Pixels>) -> Landing {
    (
        InsertTarget::Split {
            node,
            placement,
            size: None,
        },
        bounds,
    )
}
