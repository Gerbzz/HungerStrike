//! Small local display and planning settings stored alongside budgets in the app state.

use crate::store::Store;

const THEMES: [&str; 3] = ["light", "dark", "system"];

/// The saved theme setting, or `None` when it was never changed.
pub fn ui_theme(store: &Store) -> Result<Option<String>, String> {
    Ok(store.load()?.ui_theme)
}

/// Save the theme setting. Accepts "light", "dark" or "system".
pub fn set_ui_theme(store: &mut Store, theme: &str) -> Result<(), String> {
    if !THEMES.contains(&theme) {
        return Err(format!("unknown theme: {theme}"));
    }
    let mut state = store.load()?;
    state.ui_theme = Some(theme.to_string());
    store.save(&state)
}

/// The saved budget week-start day (0 = Monday ..= 6 = Sunday). Defaults to 0 (Monday).
pub fn week_start(store: &Store) -> Result<u8, String> {
    Ok(store.load()?.week_start.filter(|d| *d <= 6).unwrap_or(0))
}

/// Persist the budget week-start day (0 = Monday ..= 6 = Sunday).
pub fn set_week_start(store: &mut Store, day: u8) -> Result<(), String> {
    if day > 6 {
        return Err("week start must be 0 (Monday) through 6 (Sunday)".into());
    }
    let mut state = store.load()?;
    state.week_start = Some(day);
    store.save(&state)
}

/// Whether reduced motion is enabled for 3D transitions. Defaults to false.
pub fn reduce_motion(store: &Store) -> Result<bool, String> {
    Ok(store.load()?.reduce_motion.unwrap_or(false))
}

/// Persist the reduced-motion preference.
pub fn set_reduce_motion(store: &mut Store, enabled: bool) -> Result<(), String> {
    let mut state = store.load()?;
    state.reduce_motion = Some(enabled);
    store.save(&state)
}

/// Saved UI zoom / text scale factor. Defaults to 1.0.
pub fn ui_scale(store: &Store) -> Result<f32, String> {
    Ok(store
        .load()?
        .ui_scale
        .filter(|s| s.is_finite() && (0.85..=1.35).contains(s))
        .unwrap_or(1.0))
}

/// Persist the UI zoom / text scale factor (0.85 ..= 1.35).
pub fn set_ui_scale(store: &mut Store, scale: f32) -> Result<(), String> {
    if !scale.is_finite() || !(0.85..=1.35).contains(&scale) {
        return Err("UI scale must be between 85% and 135%".into());
    }
    let mut state = store.load()?;
    state.ui_scale = Some(scale);
    store.save(&state)
}
