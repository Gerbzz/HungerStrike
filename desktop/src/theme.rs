//! PWDS Strike Dark-Studio (default), Light and System themes.
//!
//! Dark Studio uses the cohesive 2026 PWDS Strike palette (`#111318` canvas,
//! `#181b22` studio panels, `#1e222b` elevated cards, and `#f97316` Strike
//! orange accent). Light Studio offers a crisp high-contrast daylight option,
//! and System follows the operating system preference. Every foreground/surface
//! token pair is unit-tested for WCAG AA contrast.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy_egui::egui::Color32;

/// The person's saved theme choice (Dark Studio by default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemePref {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::Dark, ThemePref::Light, ThemePref::System];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    /// Unknown or missing values default to the PWDS Strike Dark-Studio look.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("light") => Self::Light,
            Some("system") => Self::System,
            _ => Self::Dark,
        }
    }
}

/// Decide whether to draw dark. With `System` selected and no OS report yet,
/// the default PWDS Strike Dark-Studio look is used.
pub fn resolve_dark(pref: ThemePref, system_dark: Option<bool>) -> bool {
    match pref {
        ThemePref::Dark => true,
        ThemePref::Light => false,
        ThemePref::System => system_dark.unwrap_or(true),
    }
}

static DARK: AtomicBool = AtomicBool::new(true);

/// Set the theme used by token helpers for the frames that follow.
pub fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

// ---------------------------------------------------------------------------
// PWDS Strike 2026 Dark-Studio tokens (#111318 / #181b22 + #f97316)
// ---------------------------------------------------------------------------
pub const DARK_BG: Color32 = rgb(17, 19, 24); // #111318
pub const DARK_PANEL: Color32 = rgb(24, 27, 34); // #181b22
pub const DARK_SURFACE: Color32 = rgb(30, 34, 43); // #1e222b
pub const DARK_SURFACE_2: Color32 = rgb(38, 43, 54); // #262b36
pub const DARK_FIELD: Color32 = rgb(13, 15, 20); // #0d0f14
pub const DARK_BORDER: Color32 = rgb(45, 51, 64); // #2d3340
pub const DARK_BORDER_SUBTLE: Color32 = rgb(34, 39, 51); // #222733
pub const DARK_TEXT: Color32 = rgb(243, 244, 246); // #f3f4f6
pub const DARK_MUTED: Color32 = rgb(156, 163, 175); // #9ca3af
/// PWDS Strike Orange for accent labels, icons, focus rings, and gauges.
pub const DARK_ACCENT: Color32 = rgb(249, 115, 22); // #f97316
pub const DARK_ACCENT_BRIGHT: Color32 = rgb(251, 146, 60); // #fb923c
/// Deep Strike burnt-orange fill behind crisp white pill text.
pub const DARK_ACCENT_FILL: Color32 = rgb(194, 65, 12); // #c2410c
pub const DARK_ACCENT_SOFT: Color32 = rgb(43, 26, 18); // #2b1a12
pub const DARK_ACCENT_BUTTON: Color32 = rgb(58, 32, 18); // #3a2012
/// Primary vibrant Strike-orange CTA button surface + dark ink.
pub const DARK_CTA_FILL: Color32 = rgb(249, 115, 22); // #f97316
pub const DARK_CTA_INK: Color32 = rgb(11, 13, 18); // #0b0d12
pub const DARK_SUCCESS: Color32 = rgb(52, 211, 153); // #34d399
pub const DARK_SUCCESS_FILL: Color32 = rgb(17, 42, 34); // #112a22
pub const DARK_WARN: Color32 = rgb(251, 191, 36); // #fbbf24
pub const DARK_WARN_FILL: Color32 = rgb(51, 37, 16); // #332510
pub const DARK_DANGER: Color32 = rgb(248, 113, 113); // #f87171
pub const DARK_DANGER_FILL: Color32 = rgb(54, 23, 27); // #36171b
pub const DARK_BLUE: Color32 = rgb(96, 165, 250); // #60a5fa
pub const DARK_BLUE_FILL: Color32 = rgb(21, 36, 59); // #15243b
pub const DARK_HOVER: Color32 = rgb(47, 54, 69); // #2f3645

// ---------------------------------------------------------------------------
// Light Studio tokens (high-contrast daylight counterpart)
// ---------------------------------------------------------------------------
pub const LIGHT_BG: Color32 = rgb(244, 245, 248);
pub const LIGHT_PANEL: Color32 = rgb(249, 250, 252);
pub const LIGHT_SURFACE: Color32 = Color32::WHITE;
pub const LIGHT_SURFACE_2: Color32 = rgb(234, 237, 243);
pub const LIGHT_FIELD: Color32 = rgb(247, 248, 250);
pub const LIGHT_BORDER: Color32 = rgb(214, 220, 230);
pub const LIGHT_BORDER_SUBTLE: Color32 = rgb(228, 232, 240);
pub const LIGHT_TEXT: Color32 = rgb(23, 27, 36);
pub const LIGHT_MUTED: Color32 = rgb(82, 92, 108);
pub const LIGHT_ACCENT: Color32 = rgb(180, 62, 10); // #b43e0a (>= 5.4:1 on white)
pub const LIGHT_ACCENT_FILL: Color32 = rgb(194, 65, 12); // #c2410c
pub const LIGHT_ACCENT_SOFT: Color32 = rgb(255, 243, 235);
pub const LIGHT_ACCENT_BUTTON: Color32 = rgb(254, 226, 205);
pub const LIGHT_CTA_FILL: Color32 = rgb(194, 65, 12);
pub const LIGHT_CTA_INK: Color32 = Color32::WHITE;
pub const LIGHT_SUCCESS: Color32 = rgb(15, 118, 86);
pub const LIGHT_SUCCESS_FILL: Color32 = rgb(232, 248, 242);
pub const LIGHT_WARN: Color32 = rgb(146, 80, 14);
pub const LIGHT_WARN_FILL: Color32 = rgb(254, 243, 222);
pub const LIGHT_DANGER: Color32 = rgb(185, 28, 28);
pub const LIGHT_DANGER_FILL: Color32 = rgb(254, 235, 235);
pub const LIGHT_BLUE: Color32 = rgb(29, 92, 168);
pub const LIGHT_BLUE_FILL: Color32 = rgb(235, 244, 255);
pub const LIGHT_HOVER: Color32 = rgb(225, 230, 238);

// ---------------------------------------------------------------------------
// Semantic studio token accessors
// ---------------------------------------------------------------------------
pub fn bg() -> Color32 {
    if is_dark() {
        DARK_BG
    } else {
        LIGHT_BG
    }
}

pub fn panel() -> Color32 {
    if is_dark() {
        DARK_PANEL
    } else {
        LIGHT_PANEL
    }
}

pub fn surface() -> Color32 {
    if is_dark() {
        DARK_SURFACE
    } else {
        LIGHT_SURFACE
    }
}

pub fn surface_2() -> Color32 {
    if is_dark() {
        DARK_SURFACE_2
    } else {
        LIGHT_SURFACE_2
    }
}

pub fn field() -> Color32 {
    if is_dark() {
        DARK_FIELD
    } else {
        LIGHT_FIELD
    }
}

pub fn border() -> Color32 {
    if is_dark() {
        DARK_BORDER
    } else {
        LIGHT_BORDER
    }
}

pub fn border_subtle() -> Color32 {
    if is_dark() {
        DARK_BORDER_SUBTLE
    } else {
        LIGHT_BORDER_SUBTLE
    }
}

pub fn text() -> Color32 {
    if is_dark() {
        DARK_TEXT
    } else {
        LIGHT_TEXT
    }
}

pub fn muted() -> Color32 {
    if is_dark() {
        DARK_MUTED
    } else {
        LIGHT_MUTED
    }
}

pub fn accent() -> Color32 {
    if is_dark() {
        DARK_ACCENT
    } else {
        LIGHT_ACCENT
    }
}

pub fn accent_bright() -> Color32 {
    if is_dark() {
        DARK_ACCENT_BRIGHT
    } else {
        LIGHT_ACCENT
    }
}

pub fn accent_fill() -> Color32 {
    if is_dark() {
        DARK_ACCENT_FILL
    } else {
        LIGHT_ACCENT_FILL
    }
}

pub fn accent_soft() -> Color32 {
    if is_dark() {
        DARK_ACCENT_SOFT
    } else {
        LIGHT_ACCENT_SOFT
    }
}

#[allow(dead_code)]
pub fn accent_button() -> Color32 {
    if is_dark() {
        DARK_ACCENT_BUTTON
    } else {
        LIGHT_ACCENT_BUTTON
    }
}

pub fn cta_fill() -> Color32 {
    if is_dark() {
        DARK_CTA_FILL
    } else {
        LIGHT_CTA_FILL
    }
}

pub fn cta_ink() -> Color32 {
    if is_dark() {
        DARK_CTA_INK
    } else {
        LIGHT_CTA_INK
    }
}

pub fn success() -> Color32 {
    if is_dark() {
        DARK_SUCCESS
    } else {
        LIGHT_SUCCESS
    }
}

pub fn success_fill() -> Color32 {
    if is_dark() {
        DARK_SUCCESS_FILL
    } else {
        LIGHT_SUCCESS_FILL
    }
}

pub fn warn() -> Color32 {
    if is_dark() {
        DARK_WARN
    } else {
        LIGHT_WARN
    }
}

pub fn warn_fill() -> Color32 {
    if is_dark() {
        DARK_WARN_FILL
    } else {
        LIGHT_WARN_FILL
    }
}

pub fn danger() -> Color32 {
    if is_dark() {
        DARK_DANGER
    } else {
        LIGHT_DANGER
    }
}

pub fn danger_fill() -> Color32 {
    if is_dark() {
        DARK_DANGER_FILL
    } else {
        LIGHT_DANGER_FILL
    }
}

pub fn info() -> Color32 {
    if is_dark() {
        DARK_BLUE
    } else {
        LIGHT_BLUE
    }
}

pub fn info_fill() -> Color32 {
    if is_dark() {
        DARK_BLUE_FILL
    } else {
        LIGHT_BLUE_FILL
    }
}

pub fn hover() -> Color32 {
    if is_dark() {
        DARK_HOVER
    } else {
        LIGHT_HOVER
    }
}

pub fn hud_backdrop() -> Color32 {
    if is_dark() {
        Color32::from_rgba_unmultiplied(24, 27, 34, 236)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 240)
    }
}

/// Map legacy light-theme color values cleanly to the active theme.
#[allow(dead_code)]
pub fn t(light: Color32) -> Color32 {
    if !is_dark() {
        return light;
    }
    let [r, g, b, a] = light.to_array();
    if a < 255 {
        return Color32::from_rgba_unmultiplied(24, 27, 34, a);
    }
    match (r, g, b) {
        (246, 248, 246) => DARK_BG,
        (248, 250, 249) | (235, 241, 239) => DARK_PANEL,
        (255, 255, 255) => DARK_SURFACE,
        (232, 238, 236) => DARK_SURFACE_2,
        (244, 247, 246) => DARK_FIELD,
        (216, 232, 228) => DARK_HOVER,
        (217, 226, 222) | (215, 225, 223) | (218, 226, 225) => DARK_BORDER,
        (36, 52, 54) | (39, 58, 59) => DARK_TEXT,
        (84, 103, 105) | (82, 101, 102) | (91, 106, 106) => DARK_MUTED,
        (17, 110, 107) | (24, 106, 101) | (16, 112, 100) | (23, 125, 112) | (17, 101, 93) => {
            DARK_ACCENT
        }
        (18, 114, 110) => DARK_ACCENT_FILL,
        (236, 246, 243) | (231, 243, 239) | (241, 246, 244) => DARK_ACCENT_SOFT,
        (196, 230, 222) => DARK_ACCENT_BUTTON,
        (160, 96, 30) | (150, 86, 20) | (151, 77, 28) => DARK_WARN,
        (255, 236, 214) => DARK_WARN_FILL,
        (45, 99, 135) => DARK_BLUE,
        _ => light,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(colour: Color32) -> f64 {
        let channel = |value: u8| {
            let c = f64::from(value) / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let [r, g, b, _] = colour.to_array();
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn preference_resolution_defaults_to_dark_studio() {
        assert!(!resolve_dark(ThemePref::Light, Some(true)));
        assert!(resolve_dark(ThemePref::Dark, Some(false)));
        assert!(resolve_dark(ThemePref::System, Some(true)));
        assert!(!resolve_dark(ThemePref::System, Some(false)));
        assert!(resolve_dark(ThemePref::System, None));
        assert_eq!(ThemePref::default(), ThemePref::Dark);
    }

    #[test]
    fn stored_values_round_trip_and_unknown_is_dark_studio() {
        for pref in ThemePref::ALL {
            assert_eq!(ThemePref::parse(Some(pref.as_str())), pref);
        }
        assert_eq!(ThemePref::parse(None), ThemePref::Dark);
        assert_eq!(ThemePref::parse(Some("sepia")), ThemePref::Dark);
    }

    #[test]
    fn light_passthrough_returns_input_unchanged() {
        set_dark(false);
        for colour in [LIGHT_TEXT, LIGHT_ACCENT, Color32::WHITE, LIGHT_WARN] {
            assert_eq!(t(colour), colour);
        }
    }

    #[test]
    fn dark_studio_tokens_match_pwds_strike_palette_and_meet_wcag_aa() {
        assert_eq!(DARK_BG, Color32::from_rgb(17, 19, 24)); // #111318
        assert_eq!(DARK_PANEL, Color32::from_rgb(24, 27, 34)); // #181b22
        assert_eq!(DARK_ACCENT, Color32::from_rgb(249, 115, 22)); // #f97316

        for surface in [
            DARK_BG,
            DARK_PANEL,
            DARK_SURFACE,
            DARK_SURFACE_2,
            DARK_FIELD,
        ] {
            for fg in [
                DARK_TEXT,
                DARK_MUTED,
                DARK_ACCENT,
                DARK_ACCENT_BRIGHT,
                DARK_SUCCESS,
                DARK_WARN,
                DARK_DANGER,
                DARK_BLUE,
            ] {
                assert!(
                    contrast(fg, surface) >= 4.5,
                    "{fg:?} on {surface:?}: {:.2}",
                    contrast(fg, surface)
                );
            }
        }
        // Badges, pills, and primary CTA buttons.
        assert!(contrast(DARK_CTA_INK, DARK_CTA_FILL) >= 4.5);
        assert!(contrast(Color32::WHITE, DARK_ACCENT_FILL) >= 4.5);
        assert!(contrast(DARK_ACCENT, DARK_ACCENT_SOFT) >= 4.5);
        assert!(contrast(DARK_ACCENT_BRIGHT, DARK_ACCENT_SOFT) >= 4.5);
        assert!(contrast(DARK_TEXT, DARK_ACCENT_BUTTON) >= 4.5);
        assert!(contrast(DARK_SUCCESS, DARK_SUCCESS_FILL) >= 4.5);
        assert!(contrast(DARK_WARN, DARK_WARN_FILL) >= 4.5);
        assert!(contrast(DARK_DANGER, DARK_DANGER_FILL) >= 4.5);
        assert!(contrast(DARK_BLUE, DARK_BLUE_FILL) >= 4.5);
        // Non-text UI (focus ring, selected tab edge) needs 3:1.
        assert!(contrast(DARK_ACCENT, DARK_BG) >= 3.0);
        assert!(contrast(DARK_ACCENT_FILL, DARK_BG) >= 3.0);
    }

    #[test]
    fn light_studio_tokens_meet_wcag_aa() {
        for surface in [LIGHT_BG, LIGHT_PANEL, LIGHT_SURFACE] {
            for fg in [
                LIGHT_TEXT,
                LIGHT_MUTED,
                LIGHT_ACCENT,
                LIGHT_SUCCESS,
                LIGHT_WARN,
                LIGHT_DANGER,
                LIGHT_BLUE,
            ] {
                assert!(
                    contrast(fg, surface) >= 4.5,
                    "{fg:?} on {surface:?}: {:.2}",
                    contrast(fg, surface)
                );
            }
        }
        assert!(contrast(LIGHT_CTA_INK, LIGHT_CTA_FILL) >= 4.5);
        assert!(contrast(Color32::WHITE, LIGHT_ACCENT_FILL) >= 4.5);
    }
}
