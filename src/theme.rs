//! macOS 27 Liquid Glass design tokens.
//!
//! The web version builds this look with `backdrop-filter`; GPUI has no backdrop
//! blur, so the glass is reproduced with a layered wallpaper gradient, translucent
//! fills, a bright top edge and a soft drop shadow.

use gpui::{BoxShadow, Hsla, Pixels, point, px, rgba};

#[cfg(target_os = "macos")]
pub const UI_FONT: &str = "PingFang SC";
#[cfg(not(target_os = "macos"))]
pub const UI_FONT: &str = "Noto Sans CJK SC";

#[cfg(target_os = "macos")]
pub const MONO_FONT: &str = "SF Mono";
#[cfg(not(target_os = "macos"))]
pub const MONO_FONT: &str = "Noto Sans Mono CJK SC";

/// `0xRRGGBBAA`
pub fn a(hex: u32) -> Hsla {
    rgba(hex).into()
}

/// 两段线性渐变（GPUI 的 `linear_gradient` 需要 `LinearColorStop`，不能直接吃 `Hsla`）。
pub fn grad(angle: f32, from: u32, to: u32) -> gpui::Background {
    gpui::linear_gradient(
        angle,
        gpui::linear_color_stop(a(from), 0.),
        gpui::linear_color_stop(a(to), 1.),
    )
}

/// System blue, used for primary actions and the active navigation pill.
pub fn accent() -> Hsla {
    a(0x0A84FFff)
}

pub fn accent_soft(alpha: u32) -> Hsla {
    a(0x0A84FF00 | alpha)
}

pub fn text_primary() -> Hsla {
    a(0xF3F5FAff)
}

pub fn text_secondary() -> Hsla {
    a(0xB7C0D4cc)
}

pub fn text_tertiary() -> Hsla {
    a(0x97A1B899)
}

pub fn text_on_accent() -> Hsla {
    a(0xFFFFFFff)
}

/// Base glass fill for panels.
pub fn glass() -> Hsla {
    a(0xFFFFFF0D)
}

pub fn glass_strong() -> Hsla {
    a(0xFFFFFF14)
}

pub fn glass_hover() -> Hsla {
    a(0xFFFFFF1F)
}

pub fn glass_border() -> Hsla {
    a(0xFFFFFF24)
}

pub fn glass_border_soft() -> Hsla {
    a(0xFFFFFF12)
}

pub fn divider() -> Hsla {
    a(0xFFFFFF14)
}

pub fn danger() -> Hsla {
    a(0xFF453Aff)
}

pub fn warning() -> Hsla {
    a(0xFFB020ff)
}

pub fn success() -> Hsla {
    a(0x30D158ff)
}

pub fn purple() -> Hsla {
    a(0xBF5AF2ff)
}

pub fn teal() -> Hsla {
    a(0x40C8E0ff)
}

/// Wallpaper: deep indigo → violet, low saturation.
pub fn wallpaper() -> gpui::Background {
    gpui::linear_gradient(
        145.,
        gpui::linear_color_stop(a(0x121527ff), 0.),
        gpui::linear_color_stop(a(0x2b2340ff), 0.62),
    )
}

/// A second, warmer veil laid over the wallpaper to fake the multi-stop mesh.
pub fn wallpaper_veil() -> gpui::Background {
    gpui::linear_gradient(
        35.,
        gpui::linear_color_stop(a(0x3b2f5e00), 0.35),
        gpui::linear_color_stop(a(0x4a3a7a33), 0.9),
    )
}

pub fn panel_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: a(0x00000040),
            offset: point(px(0.), px(18.)),
            blur_radius: px(42.),
            spread_radius: px(-12.),
        },
        BoxShadow {
            color: a(0x00000026),
            offset: point(px(0.), px(2.)),
            blur_radius: px(8.),
            spread_radius: px(0.),
        },
    ]
}

pub fn floating_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: a(0x00000059),
        offset: point(px(0.), px(24.)),
        blur_radius: px(56.),
        spread_radius: px(-8.),
    }]
}

pub fn card_radius() -> Pixels {
    px(14.)
}

pub const RADIUS_PANEL: f32 = 14.;
pub const RADIUS_CONTROL: f32 = 8.;
pub const RADIUS_FLOAT: f32 = 18.;
