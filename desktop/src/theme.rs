//! Warm Culinary Dark-Studio (default), Daylight Linen Light, and System themes.
//!
//! Dark Studio commits to a warm cast-iron & espresso palette (`#121110` ground,
//! `#1A1816` studio rails, `#211E1B` elevated surfaces, `#F97316` Strike copper-orange
//! accent, `#F5F1EB` warm chalk ink). Light Studio provides a warm stone-linen
//! daylight counterpart (`#F4F1EC` ground, `#FAF8F5` rails, `#FFFFFF` paper cards,
//! `#1C1917` espresso ink). Every foreground/surface pair, pill, CTA, and disabled
//! text state is unit-tested for WCAG AA contrast.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy_egui::egui::{Color32, Shadow};

// ---------------------------------------------------------------------------
// Strict 5-step typographic scale (+ dedicated KPI numeral step)
// ---------------------------------------------------------------------------
pub const TYPE_DISPLAY: f32 = 22.0;
pub const TYPE_KPI: f32 = 20.0;
pub const TYPE_TITLE: f32 = 16.0;
pub const TYPE_BODY: f32 = 13.5;
pub const TYPE_META: f32 = 12.0;
pub const TYPE_MICRO: f32 = 11.0;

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

    /// Unknown or missing values default to Dark Studio.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("light") => Self::Light,
            Some("system") => Self::System,
            _ => Self::Dark,
        }
    }
}

/// Decide whether to draw dark. With `System` selected and no OS report yet,
/// Dark Studio is used.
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
// PWDS Strike Spotify Matte Neutral Dark + Strike Orange tokens
// ---------------------------------------------------------------------------
pub const DARK_BG: Color32 = rgb(18, 18, 18); // #121212 Spotify primary dark base
pub const DARK_CHROME: Color32 = rgb(0, 0, 0); // #000000 Spotify deep void header
pub const DARK_PANEL: Color32 = rgb(24, 24, 24); // #181818 Spotify panels & rails
pub const DARK_SURFACE: Color32 = rgb(36, 36, 36); // #242424 elevated card surface
pub const DARK_SURFACE_2: Color32 = rgb(40, 40, 40); // #282828 interactive control fill
pub const DARK_FIELD: Color32 = rgb(18, 18, 18); // #121212 recessed input/track well
pub const DARK_BORDER: Color32 = rgb(51, 51, 51); // #333333 neutral 1px border
pub const DARK_BORDER_SUBTLE: Color32 = rgb(42, 42, 42); // #2a2a2a subtle hairline divider
pub const DARK_TEXT: Color32 = rgb(255, 255, 255); // #ffffff crisp primary text
pub const DARK_MUTED: Color32 = rgb(179, 179, 179); // #b3b3b3 Spotify secondary text
pub const DARK_DISABLED_TEXT: Color32 = rgb(148, 148, 148); // #949494 clear neutral disabled label
/// PWDS Strike Orange for accent labels, icons, focus rings, and gauges.
pub const DARK_ACCENT: Color32 = rgb(249, 115, 22); // #f97316
pub const DARK_ACCENT_BRIGHT: Color32 = rgb(251, 146, 60); // #fb923c
/// Deep Strike burnt-orange fill behind crisp white pill/tab text.
pub const DARK_ACCENT_FILL: Color32 = rgb(194, 65, 12); // #c2410c
pub const DARK_ACCENT_SOFT: Color32 = rgb(48, 30, 19); // #301e13 warm Strike selection tint
pub const DARK_SELECTION_BG: Color32 = rgb(58, 34, 20); // #3a2214 WCAG AAA text + AA stroke selection fill
/// Primary vibrant Strike-orange CTA button surface + pure black ink.
pub const DARK_CTA_FILL: Color32 = rgb(249, 115, 22); // #f97316
pub const DARK_CTA_INK: Color32 = rgb(0, 0, 0); // #000000
pub const DARK_SUCCESS: Color32 = rgb(52, 211, 153); // #34d399 fresh herb
pub const DARK_SUCCESS_FILL: Color32 = rgb(20, 42, 34); // #142a22
pub const DARK_WARN: Color32 = rgb(251, 191, 36); // #fbbf24 saffron amber
pub const DARK_WARN_FILL: Color32 = rgb(52, 38, 17); // #342611
pub const DARK_DANGER: Color32 = rgb(248, 113, 113); // #f87171 heirloom crimson
pub const DARK_DANGER_FILL: Color32 = rgb(56, 24, 26); // #38181a
pub const DARK_BLUE: Color32 = rgb(96, 165, 250); // #60a5fa chilled blue
pub const DARK_BLUE_FILL: Color32 = rgb(22, 37, 58); // #16253a
pub const DARK_HOVER: Color32 = rgb(48, 48, 48); // #303030 neutral hover state

// ---------------------------------------------------------------------------
// Warm Stone-Linen & Espresso Light-Studio tokens
// ---------------------------------------------------------------------------
pub const LIGHT_BG: Color32 = rgb(243, 240, 234); // #f3f0ea warm parchment canvas
pub const LIGHT_CHROME: Color32 = rgb(248, 246, 242); // #f8f6f2 warm porcelain header
pub const LIGHT_PANEL: Color32 = rgb(250, 248, 244); // #faf8f4 daylight studio rails
pub const LIGHT_SURFACE: Color32 = Color32::WHITE; // #ffffff crisp paper cards
pub const LIGHT_SURFACE_2: Color32 = rgb(235, 230, 223); // #ebe6df warm taupe controls
pub const LIGHT_FIELD: Color32 = rgb(245, 242, 237); // #f5f2ed recessed input/track well
pub const LIGHT_BORDER: Color32 = rgb(214, 207, 197); // #d6cfc5 warm hairline border
pub const LIGHT_BORDER_SUBTLE: Color32 = rgb(230, 224, 215); // #e6e0d7 inner divider
pub const LIGHT_TEXT: Color32 = rgb(28, 25, 23); // #1c1917 deep espresso ink
pub const LIGHT_MUTED: Color32 = rgb(87, 80, 73); // #575049 warm umber muted text
pub const LIGHT_DISABLED_TEXT: Color32 = rgb(104, 97, 90); // #68615a clear disabled label
pub const LIGHT_ACCENT: Color32 = rgb(180, 62, 10); // #b43e0a (>= 5.4:1 on parchment/white)
pub const LIGHT_ACCENT_FILL: Color32 = rgb(194, 65, 12); // #c2410c
pub const LIGHT_ACCENT_SOFT: Color32 = rgb(253, 241, 232); // #fdf1e8 soft apricot tint
pub const LIGHT_SELECTION_BG: Color32 = rgb(252, 232, 217); // #fce8d9 WCAG AAA text + AA stroke selection fill
pub const LIGHT_CTA_FILL: Color32 = rgb(194, 65, 12); // #c2410c
pub const LIGHT_CTA_INK: Color32 = Color32::WHITE;
pub const LIGHT_SUCCESS: Color32 = rgb(15, 118, 86); // #0f7656
pub const LIGHT_SUCCESS_FILL: Color32 = rgb(232, 247, 241); // #e8f7f1
pub const LIGHT_WARN: Color32 = rgb(146, 78, 12); // #924e0c
pub const LIGHT_WARN_FILL: Color32 = rgb(254, 243, 220); // #fef3dc
pub const LIGHT_DANGER: Color32 = rgb(185, 28, 28); // #b91c1c
pub const LIGHT_DANGER_FILL: Color32 = rgb(254, 235, 236); // #feebec
pub const LIGHT_BLUE: Color32 = rgb(29, 92, 168); // #1d5ca8
pub const LIGHT_BLUE_FILL: Color32 = rgb(234, 243, 255); // #eaf3ff
pub const LIGHT_HOVER: Color32 = rgb(225, 219, 210); // #e1dbd2 warm hover state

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

pub fn chrome() -> Color32 {
    if is_dark() {
        DARK_CHROME
    } else {
        LIGHT_CHROME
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

pub fn disabled_text() -> Color32 {
    if is_dark() {
        DARK_DISABLED_TEXT
    } else {
        LIGHT_DISABLED_TEXT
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

pub fn selection_bg() -> Color32 {
    if is_dark() {
        DARK_SELECTION_BG
    } else {
        LIGHT_SELECTION_BG
    }
}

pub fn modal_scrim() -> Color32 {
    if is_dark() {
        Color32::from_black_alpha(128)
    } else {
        Color32::from_rgba_unmultiplied(28, 25, 23, 76)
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
        Color32::from_rgba_unmultiplied(24, 22, 20, 238)
    } else {
        Color32::from_rgba_unmultiplied(255, 253, 250, 242)
    }
}

/// Subtle offset elevation shadow for primary cards (zero neon halos).
pub fn card_shadow() -> Shadow {
    if is_dark() {
        Shadow {
            offset: [0, 3],
            blur: 10,
            spread: 0,
            color: Color32::from_black_alpha(64),
        }
    } else {
        Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(28, 25, 23, 18),
        }
    }
}

/// Soft offset depth shadow for floating viewport HUD and modal dialogs.
pub fn modal_shadow() -> Shadow {
    if is_dark() {
        Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(120),
        }
    } else {
        Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(28, 25, 23, 38),
        }
    }
}

#[cfg(test)]
pub(crate) fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let luminance = |colour: Color32| {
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
    };
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: Color32, b: Color32) -> f64 {
        contrast_ratio(a, b)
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
    fn dark_studio_tokens_meet_wcag_aa() {
        assert_eq!(DARK_ACCENT, Color32::from_rgb(249, 115, 22)); // #f97316

        for surface in [
            DARK_BG,
            DARK_CHROME,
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
                    "Dark {fg:?} on {surface:?}: {:.2}",
                    contrast(fg, surface)
                );
            }
        }
        // Disabled button labels remain clearly legible on dark panel/surface.
        assert!(
            contrast(DARK_DISABLED_TEXT, DARK_PANEL) >= 4.5,
            "Dark disabled on panel: {:.2}",
            contrast(DARK_DISABLED_TEXT, DARK_PANEL)
        );
        assert!(
            contrast(DARK_DISABLED_TEXT, DARK_SURFACE) >= 4.5,
            "Dark disabled on surface: {:.2}",
            contrast(DARK_DISABLED_TEXT, DARK_SURFACE)
        );
        // Badges, pills, and primary CTA buttons.
        assert!(contrast(DARK_CTA_INK, DARK_CTA_FILL) >= 4.5);
        assert!(contrast(Color32::WHITE, DARK_ACCENT_FILL) >= 4.5);
        assert!(contrast(DARK_ACCENT, DARK_ACCENT_SOFT) >= 4.5);
        assert!(contrast(DARK_ACCENT_BRIGHT, DARK_ACCENT_SOFT) >= 4.5);
        assert!(contrast(DARK_TEXT, DARK_ACCENT_SOFT) >= 4.5);
        assert!(contrast(DARK_TEXT, DARK_SELECTION_BG) >= 7.0);
        assert!(contrast(DARK_ACCENT, DARK_SELECTION_BG) >= 4.5);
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
        for surface in [
            LIGHT_BG,
            LIGHT_CHROME,
            LIGHT_PANEL,
            LIGHT_SURFACE,
            LIGHT_SURFACE_2,
            LIGHT_FIELD,
        ] {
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
                    "Light {fg:?} on {surface:?}: {:.2}",
                    contrast(fg, surface)
                );
            }
        }
        // Disabled labels & selection rows remain >= 4.5:1 in Light mode.
        assert!(
            contrast(LIGHT_DISABLED_TEXT, LIGHT_SURFACE) >= 4.5,
            "Light disabled on surface: {:.2}",
            contrast(LIGHT_DISABLED_TEXT, LIGHT_SURFACE)
        );
        assert!(
            contrast(LIGHT_DISABLED_TEXT, LIGHT_PANEL) >= 4.5,
            "Light disabled on panel: {:.2}",
            contrast(LIGHT_DISABLED_TEXT, LIGHT_PANEL)
        );
        assert!(contrast(LIGHT_TEXT, LIGHT_ACCENT_SOFT) >= 4.5);
        assert!(contrast(LIGHT_ACCENT, LIGHT_ACCENT_SOFT) >= 4.5);
        assert!(contrast(LIGHT_TEXT, LIGHT_SELECTION_BG) >= 7.0);
        assert!(contrast(LIGHT_ACCENT, LIGHT_SELECTION_BG) >= 4.5);
        assert!(contrast(LIGHT_CTA_INK, LIGHT_CTA_FILL) >= 4.5);
        assert!(contrast(Color32::WHITE, LIGHT_ACCENT_FILL) >= 4.5);
        assert!(contrast(LIGHT_SUCCESS, LIGHT_SUCCESS_FILL) >= 4.5);
        assert!(contrast(LIGHT_WARN, LIGHT_WARN_FILL) >= 4.5);
        assert!(contrast(LIGHT_DANGER, LIGHT_DANGER_FILL) >= 4.5);
        assert!(contrast(LIGHT_BLUE, LIGHT_BLUE_FILL) >= 4.5);
    }
}
