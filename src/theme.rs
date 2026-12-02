use gpui_kit::{
    App,
    component::{Theme, ThemeMode},
    rgb,
};

pub fn apply(mode: ThemeMode, cx: &mut App) {
    Theme::change(mode, None, cx);

    Theme::update(cx, |theme| {
        if mode.is_dark() {
            dark(theme);
        } else {
            light(theme);
        }

        // Shared settings
        theme.focus_ring = false;
    });
}

fn dark(theme: &mut Theme) {
    theme.background = rgb(0x181818).into();
    theme.foreground = rgb(0xe8e8e8).into();

    theme.sidebar = rgb(0x1c1c1c).into();
    theme.sidebar_foreground = rgb(0xe8e8e8).into();

    theme.primary = rgb(0x505050).into();
    theme.primary_foreground = rgb(0xffffff).into();

    theme.secondary = rgb(0x252525).into();
    theme.secondary_foreground = rgb(0xe8e8e8).into();
    theme.secondary_hover = rgb(0x303030).into();
    theme.secondary_active = rgb(0x363636).into();

    theme.muted = rgb(0x303030).into();
    theme.muted_foreground = rgb(0x909090).into();

    theme.accent = rgb(0x303030).into();
    theme.accent_foreground = rgb(0xffffff).into();

    theme.popover = rgb(0x252525).into();
    theme.popover_foreground = rgb(0xe8e8e8).into();

    theme.border = rgb(0x333333).into();
    theme.input = rgb(0x404040).into();
    theme.ring = rgb(0x606060).into();
    theme.caret = rgb(0xffffff).into();

    theme.progress_bar = rgb(0xffffff).into();
}

fn light(theme: &mut Theme) {
    theme.background = rgb(0xffffff).into();
    theme.foreground = rgb(0x202020).into();

    theme.sidebar = rgb(0xf5f5f5).into();
    theme.sidebar_foreground = rgb(0x202020).into();

    theme.primary = rgb(0x404040).into();
    theme.primary_foreground = rgb(0xffffff).into();

    theme.secondary = rgb(0xeeeeee).into();
    theme.secondary_foreground = rgb(0x202020).into();
    theme.secondary_hover = rgb(0xe5e5e5).into();
    theme.secondary_active = rgb(0xdadada).into();

    theme.muted = rgb(0xe5e5e5).into();
    theme.muted_foreground = rgb(0x707070).into();

    theme.accent = rgb(0xe8e8e8).into();
    theme.accent_foreground = rgb(0x202020).into();

    theme.popover = rgb(0xffffff).into();
    theme.popover_foreground = rgb(0x202020).into();

    theme.border = rgb(0xdcdcdc).into();
    theme.input = rgb(0xc8c8c8).into();
    theme.ring = rgb(0x909090).into();
    theme.caret = rgb(0x202020).into();

    theme.progress_bar = rgb(0x404040).into();
}
