use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, rgb};

/// Install the optional dark editor palette after `gpui_kit::init`. Override roles with `Theme::update`.
pub fn install(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        // Neutral surfaces are opaque: the same tone on every pane without stacked alpha.
        theme.background = ink(0x1d1d1d);
        theme.foreground = ink(0xefefef);
        theme.sidebar = ink(0x272727);
        theme.sidebar_foreground = theme.foreground;
        theme.muted = ink(0x303030);
        theme.muted_foreground = ink(0xb2b2b2);
        theme.secondary = theme.muted;
        theme.secondary_hover = ink(0x363636);
        theme.secondary_active = ink(0x404040);
        theme.secondary_foreground = theme.foreground;
        theme.button = theme.secondary;
        theme.button_hover = theme.secondary_hover;
        theme.button_active = theme.secondary_active;
        theme.button_foreground = theme.foreground;
        // The kit calls selected *fill* accent. The actual chromatic mark is primary.
        theme.accent = ink(0x414141);
        theme.accent_foreground = theme.foreground;
        theme.primary = ink(0x74c9ff);
        theme.primary_foreground = theme.background;
        theme.border = ink(0x3c3c3c);
        theme.sidebar_border = theme.border;
        theme.input = ink(0x515151);
        theme.ring = theme.primary;
        theme.drag_border = theme.ring;
        theme.tab_bar = theme.sidebar;
        theme.tab_bar_segmented = theme.background;
        theme.tab_active = theme.accent;
        theme.tab_foreground = theme.muted_foreground;
        theme.tab_active_foreground = theme.foreground;
        theme.popover = ink(0x303030);
        theme.popover_foreground = theme.foreground;
        theme.colors.list = theme.popover;
        theme.list_hover = theme.secondary_hover;
        theme.list_active = theme.accent;
        theme.scrollbar_thumb = ink(0x626262);
        theme.scrollbar_thumb_hover = ink(0x848484);
        theme.radius_lg = gpui_kit::px(6.);
        theme.sidebar_accent = theme.accent;
        theme.sidebar_accent_foreground = theme.accent_foreground;
        theme.sidebar_primary = theme.primary;
        theme.sidebar_primary_foreground = theme.primary_foreground;
    });
}

fn ink(value: u32) -> Hsla {
    rgb(value).into()
}
