//! Editor chrome. The shared logical-pixel grid keeps toolbar hit targets, dock
//! extents and measured segment labels aligned with the original desktop shell.
use gpui_kit::{
    component::{
        ActiveTheme, Sizable,
        button::Button,
        description_list::{DescriptionItem, DescriptionList},
    },
    prelude::FluentBuilder,
    *,
};

pub const PANEL_INSET: Pixels = px(12.);
pub const DOCK_GAP: Pixels = px(4.);
pub const DOCK_RADIUS: Pixels = px(6.);
pub const PROPERTY_NAME_SHARE: f32 = 0.4;

/// Shared split for inspector fields. Only the controls inside the value
/// column may wrap; they never move underneath the name.
pub fn property_row(name: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .child(
            div()
                .w(relative(PROPERTY_NAME_SHARE))
                .flex_shrink_0()
                .pr(CONTROL_GAP)
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(name.into()),
        )
        .child(div().flex_1().min_w_0().child(value))
}

/// Each leaf owns half the gutter. Siblings therefore share one gap even
/// across nested splits, without moving or shrinking the dock's drag handles.
pub fn dock_frame(content: impl IntoElement, cx: &App) -> Div {
    let gutter = DOCK_GAP / 2.;
    div()
        .relative()
        .size_full()
        .min_w_0()
        .min_h_0()
        .p(gutter)
        .bg(cx.theme().background)
        .child(dock_surface(cx).child(content))
        // GPUI clips children to rectangles, not radii. Paint only the gutter
        // over full-bleed children so their square corners cannot peek through.
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(DOCK_RADIUS + gutter)
                .border(gutter)
                .border_color(cx.theme().background),
        )
}

/// The content owns its border; resize hitboxes stay outside this surface.
pub fn dock_surface(cx: &App) -> Div {
    div()
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .rounded(DOCK_RADIUS)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().sidebar)
        .overflow_hidden()
}

pub const WINDOW_HEADER: Pixels = px(40.);
pub const CONTROL_GAP: Pixels = px(6.);
pub const GROUP_GAP: Pixels = px(8.);
pub const PANEL_HEADER: Pixels = px(36.);
pub const LABEL_SIZE: Pixels = px(13.);

#[derive(Clone, Copy)]
pub enum Density {
    Compact,
    Standard,
}

impl Density {
    pub fn button(self, button: Button, icon_only: bool) -> Button {
        let (height, padding) = match self {
            Self::Compact => (px(24.), px(8.)),
            Self::Standard => (px(32.), px(12.)),
        };
        // Override the component's rem-based defaults with workspace metrics.
        let button = button
            .small()
            .h(height)
            .rounded(px(4.))
            .text_size(LABEL_SIZE);
        if icon_only {
            button.w(height).px_0()
        } else {
            button.px(padding)
        }
    }

    pub fn glyph_size(self) -> Pixels {
        match self {
            Self::Compact => px(14.),
            Self::Standard => px(16.),
        }
    }
}

/// Only empty space is a native caption hit target. Menus and mode buttons
/// remain ordinary client controls; the OS handles move, double-click and snap.
pub fn title_drag_space() -> Div {
    div()
        .flex_1()
        .h_full()
        .when(cfg!(target_os = "windows"), |space| {
            space.window_control_area(WindowControlArea::Drag)
        })
}

#[cfg(target_os = "windows")]
pub fn window_controls(
    window: &Window,
    cx: &App,
    close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    use gpui_kit::component::{Icon, IconName};

    let maximized = window.is_maximized();
    let theme = cx.theme();
    let ring = theme.ring;
    let button = |id, label, glyph, area, hover, pressed, ink| {
        gpui_kit::base::Button::new(id)
            .accessibility_label(label)
            .window_control_area(area)
            .w(px(46.))
            .h_full()
            .flex_shrink_0()
            .hover(move |style| style.bg(hover).text_color(ink))
            .active(move |style| style.bg(pressed).text_color(ink))
            .focus_visible(move |style| style.border_1().border_color(ring))
            .child(Icon::new(glyph).with_size(px(14.)))
    };
    let minimize = button(
        "window-minimize",
        "最小化",
        IconName::WindowMinimize,
        WindowControlArea::Min,
        theme.secondary_hover,
        theme.secondary_active,
        theme.foreground,
    );
    let maximize = button(
        "window-maximize",
        if maximized { "还原" } else { "最大化" },
        if maximized {
            IconName::WindowRestore
        } else {
            IconName::WindowMaximize
        },
        WindowControlArea::Max,
        theme.secondary_hover,
        theme.secondary_active,
        theme.foreground,
    );
    let dismiss = button(
        "window-close",
        "关闭",
        IconName::WindowClose,
        WindowControlArea::Close,
        theme.danger,
        theme.danger_active,
        theme.danger_foreground,
    );
    // Native caption mouse input already performs these actions; only the
    // button's keyboard / accessibility activation needs explicit handling.
    div()
        .h_full()
        .flex()
        .flex_shrink_0()
        .child(minimize.on_click(|event, window, _| {
            if event.is_keyboard() {
                window.minimize_window();
            }
        }))
        .child(maximize.on_click(|event, window, _| {
            if event.is_keyboard() {
                window.zoom_window();
            }
        }))
        .child(dismiss.on_click(move |event, window, cx| {
            if event.is_keyboard() {
                close(event, window, cx);
            }
        }))
}

pub fn caption(s: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(Into::<SharedString>::into(s))
}

pub fn measure(s: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .text_xs()
        .font_family(cx.theme().mono_font_family.clone())
        .text_color(cx.theme().foreground)
        .child(Into::<SharedString>::into(s))
}

/// Short section label inside a panel; weight and muted ink, no uppercase
/// (CJK copy) and no extra color.
pub fn eyebrow(s: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(cx.theme().muted_foreground)
        .child(s.into())
}

/// One inspector section: a hairline owned by the section, then its label.
pub fn block(title: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .flex_shrink_0()
        .gap(CONTROL_GAP)
        .pt(GROUP_GAP)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(eyebrow(title, cx))
}

pub fn vsep(cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .w_px()
        .h_4()
        .mx_1()
        .bg(cx.theme().border)
}

/// Align the titles of adjacent panels with the central toolbar.
pub fn region_header(s: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .h(PANEL_HEADER)
        .flex()
        .items_center()
        .justify_between()
        .gap(GROUP_GAP)
        .flex_shrink_0()
        .px(PANEL_INSET)
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(s.into()),
        )
}

pub fn metric(label: impl Into<SharedString>, value: impl Into<SharedString>, cx: &App) -> Div {
    property_row(label, measure(value, cx), cx)
}

pub fn keycap(key: &'static str, cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .px_1()
        .rounded(cx.theme().semantic_tokens().radius.sm)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .text_xs()
        .font_family(cx.theme().mono_font_family.clone())
        .text_color(cx.theme().foreground)
        .child(key)
}

pub fn key_hint(key: &'static str, what: &'static str, cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .flex_shrink_0()
        .child(keycap(key, cx))
        .child(caption(what, cx))
}

/// Toolbar with the same baseline and insets as `region_header`.
pub fn toolbar(cx: &App) -> Div {
    div()
        .w_full()
        .h(PANEL_HEADER)
        .flex()
        .items_center()
        .gap(CONTROL_GAP)
        .px(PANEL_INSET)
        .flex_shrink_0()
        .bg(cx.theme().sidebar)
        .border_b_1()
        .border_color(cx.theme().border)
}

pub fn status_bar(cx: &App) -> Div {
    div()
        .h_7()
        .flex()
        .items_center()
        .gap(PANEL_INSET)
        .px(PANEL_INSET)
        .flex_shrink_0()
        .bg(cx.theme().background)
}

/// Fixed header; add a scrolling body and an optional fixed footer as children.
pub fn inspector(title: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .bg(cx.theme().sidebar)
        .child(region_header(title, cx))
}

pub fn inspector_body(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p(PANEL_INSET)
        .flex()
        .flex_col()
        .gap(PANEL_INSET)
}

pub fn property_list(label_width: impl Into<DefiniteLength>) -> DescriptionList {
    DescriptionList::horizontal()
        .columns(1)
        .label_width(label_width)
        .bordered(false)
}

pub fn property(label: impl IntoElement, value: impl IntoElement, cx: &App) -> DescriptionItem {
    DescriptionItem::new(
        div()
            .h(px(26.))
            .flex()
            .items_center()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(label)
            .into_any_element(),
    )
    .value(value.into_any_element())
}
