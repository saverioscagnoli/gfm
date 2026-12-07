use gpui::App;
use gpui::Global;
use gpui::rgb;
use traccia::info;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub is_dark: bool,

    pub background: gpui::Rgba,
    pub surface: gpui::Rgba,
    pub surface_raised: gpui::Rgba,
    pub surface_hover: gpui::Rgba,
    pub surface_pressed: gpui::Rgba,

    pub foreground: gpui::Rgba,
    pub muted_foreground: gpui::Rgba,
    pub disabled_foreground: gpui::Rgba,

    pub border: gpui::Rgba,
    pub border_strong: gpui::Rgba,
    pub focus_ring: gpui::Rgba,

    pub primary: gpui::Rgba,
    pub primary_hover: gpui::Rgba,
    pub primary_pressed: gpui::Rgba,
    pub on_primary: gpui::Rgba,

    pub secondary: gpui::Rgba,
    pub secondary_hover: gpui::Rgba,
    pub secondary_pressed: gpui::Rgba,
    pub on_secondary: gpui::Rgba,

    pub selection_background: gpui::Rgba,
    pub selection_foreground: gpui::Rgba,

    pub success: gpui::Rgba,
    pub warning: gpui::Rgba,
    pub danger: gpui::Rgba,
    pub danger_hover: gpui::Rgba,
    pub danger_pressed: gpui::Rgba,
    pub on_danger: gpui::Rgba,
}

impl Global for Theme {}

impl Theme {
    pub fn light() -> Self {
        Self {
            is_dark: false,

            background: rgb(0xF5F5F5),
            surface: rgb(0xFAFAFA),
            surface_raised: rgb(0xFFFFFF),
            surface_hover: rgb(0xEBEBEB),
            surface_pressed: rgb(0xDCDCDC),

            foreground: rgb(0x252525),
            muted_foreground: rgb(0x5F5F5B),
            disabled_foreground: rgb(0x858580),

            border: rgb(0xD6D6D6),
            border_strong: rgb(0x8A8A86),
            focus_ring: rgb(0x806238),

            primary: rgb(0x735B38),
            primary_hover: rgb(0x634D2E),
            primary_pressed: rgb(0x513E24),
            on_primary: rgb(0xFFFFFF),

            secondary: rgb(0xE7E7E7),
            secondary_hover: rgb(0xDCDCDC),
            secondary_pressed: rgb(0xD1D1D1),
            on_secondary: rgb(0x292929),

            selection_background: rgb(0xE8D8BD),
            selection_foreground: rgb(0x352A1C),

            success: rgb(0x336944),
            warning: rgb(0x845600),
            danger: rgb(0xA44039),
            danger_hover: rgb(0x90352F),
            danger_pressed: rgb(0x782C27),
            on_danger: rgb(0xFFFFFF),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,

            background: rgb(0x252525),
            surface: rgb(0x2C2C2C),
            surface_raised: rgb(0x343434),
            surface_hover: rgb(0x3D3D3D),
            surface_pressed: rgb(0x494949),

            foreground: rgb(0xEEEEEC),
            muted_foreground: rgb(0xB8B8B4),
            disabled_foreground: rgb(0x898985),

            border: rgb(0x414141),
            border_strong: rgb(0x70706C),
            focus_ring: rgb(0xE8D2A9),

            primary: rgb(0xD6BF96),
            primary_hover: rgb(0xE4CFAE),
            primary_pressed: rgb(0xC2A980),
            on_primary: rgb(0x29231A),

            secondary: rgb(0x3A3A3A),
            secondary_hover: rgb(0x464646),
            secondary_pressed: rgb(0x323232),
            on_secondary: rgb(0xEEEEEC),

            selection_background: rgb(0x554937),
            selection_foreground: rgb(0xF6F0E6),

            success: rgb(0x91BE98),
            warning: rgb(0xE8B665),
            danger: rgb(0xE39790),
            danger_hover: rgb(0xF0ABA4),
            danger_pressed: rgb(0xCD827C),
            on_danger: rgb(0x301B19),
        }
    }

    pub fn apply(self, cx: &mut App) {
        if self.is_dark {
            info!("set dark theme");
        } else {
            info!("set light theme");
        }

        cx.set_global(self);
    }
}
