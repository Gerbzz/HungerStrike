mod data;
mod kitchen;
mod meals;
mod receipt;
mod spending;

use std::sync::Arc;

use bevy_egui::egui::{self, Color32, RichText};

use crate::theme;
use crate::{AppAction, AppState, Tab};

/// Elevated rounded studio card container.
pub(super) fn studio_card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(theme::surface())
        .stroke(egui::Stroke::new(1.0_f32, theme::border()))
        .corner_radius(10)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

/// Compact recessed sub-card for nested metadata, rows, or empty states.
pub(super) fn subtle_card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(theme::panel())
        .stroke(egui::Stroke::new(1.0_f32, theme::border_subtle()))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

pub(super) fn section_eyebrow(ui: &mut egui::Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .size(11.0)
            .strong()
            .color(theme::accent()),
    );
}

pub(super) fn pill_badge(ui: &mut egui::Ui, label: &str, fg: Color32, bg: Color32) {
    egui::Frame::default()
        .fill(bg)
        .corner_radius(5)
        .inner_margin(egui::Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(11.0).strong().color(fg));
        });
}

pub(super) fn primary_cta(
    ui: &mut egui::Ui,
    enabled: bool,
    label: impl Into<String>,
) -> egui::Response {
    let label = label.into();
    let fg = if enabled {
        theme::cta_ink()
    } else {
        theme::muted()
    };
    let fill = if enabled {
        theme::cta_fill()
    } else {
        theme::surface_2()
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).size(14.0).strong().color(fg))
            .fill(fill)
            .stroke(egui::Stroke::new(
                1.0_f32,
                if enabled {
                    theme::accent()
                } else {
                    theme::border()
                },
            ))
            .corner_radius(7)
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

pub(super) fn secondary_button(
    ui: &mut egui::Ui,
    enabled: bool,
    label: impl Into<String>,
) -> egui::Response {
    let label = label.into();
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).size(13.5).color(if enabled {
            theme::text()
        } else {
            theme::muted()
        }))
        .fill(theme::surface_2())
        .stroke(egui::Stroke::new(1.0_f32, theme::border()))
        .corner_radius(7)
        .min_size(egui::vec2(0.0, 30.0)),
    )
}

pub(super) fn stat_card(
    ui: &mut egui::Ui,
    label: &str,
    value: String,
    subtitle: &str,
    accent: Color32,
    min_width: f32,
) {
    egui::Frame::default()
        .fill(theme::surface())
        .stroke(egui::Stroke::new(1.0_f32, theme::border()))
        .corner_radius(9)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(min_width);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new(label.to_ascii_uppercase())
                    .size(10.5)
                    .strong()
                    .color(theme::muted()),
            );
            ui.label(RichText::new(value).size(20.0).strong().color(accent));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(11.5).color(theme::muted()));
            }
        });
}

pub(super) fn kv_row(ui: &mut egui::Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.5).color(theme::muted()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(14.0)
                    .strong()
                    .color(theme::text()),
            );
        });
    });
}

/// "2026-10-10", "2026-10-10 (estimate)" or "unknown".
pub(super) fn expiry_label(date: Option<&str>, estimated: bool) -> String {
    match (date, estimated) {
        (Some(date), true) => format!("{date} (estimate)"),
        (Some(date), false) => date.to_string(),
        (None, _) => "unknown".into(),
    }
}

pub(crate) fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}${}.{:02}", absolute / 100, absolute % 100)
}

pub(super) fn days_until_expiry(expiry: Option<&str>, planning_date: &str) -> Option<i64> {
    let expiry =
        expiry.and_then(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())?;
    let planning = chrono::NaiveDate::parse_from_str(planning_date, "%Y-%m-%d").ok()?;
    Some(expiry.signed_duration_since(planning).num_days())
}

pub(super) fn expiry_before_planning_date(expiry: Option<&str>, planning_date: &str) -> bool {
    days_until_expiry(expiry, planning_date).is_some_and(|days| days < 0)
}

pub(super) fn parse_budget_dollars(input: &str) -> Option<i64> {
    let text = input
        .trim()
        .strip_prefix('$')
        .unwrap_or(input.trim())
        .trim();
    let (dollars, cents) = text.split_once('.').unwrap_or((text, ""));
    let groups: Vec<_> = dollars.split(',').collect();
    let grouped_correctly = !groups[0].is_empty()
        && groups[0].len() <= 3
        && groups[0].bytes().all(|byte| byte.is_ascii_digit())
        && groups
            .iter()
            .skip(1)
            .all(|group| group.len() == 3 && group.bytes().all(|byte| byte.is_ascii_digit()));
    if dollars.is_empty()
        || (groups.len() > 1 && !grouped_correctly)
        || (groups.len() == 1 && !dollars.bytes().all(|byte| byte.is_ascii_digit()))
        || cents.len() > 2
        || !cents.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let dollars = dollars.replace(',', "").parse::<i64>().ok()?;
    let cents = match cents.len() {
        0 => 0,
        1 => cents.parse::<i64>().ok()?.checked_mul(10)?,
        _ => cents.parse::<i64>().ok()?,
    };
    dollars
        .checked_mul(100)?
        .checked_add(cents)
        .filter(|value| *value <= 100_000_000)
}

/// Parse "$4.29", "4.29", "-1.79" or "4" into cents.
pub(super) fn parse_money(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    let (negative, body) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    let cents = parse_budget_dollars(body)?;
    Some(if negative { -cents } else { cents })
}

fn brand_texture(ctx: &egui::Context, name: &str, png: &[u8]) -> Option<egui::TextureHandle> {
    let decoded = image::load_from_memory(png).ok()?.into_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw()),
        egui::TextureOptions::LINEAR,
    ))
}

/// Recolor `PWDS-logo.png` using its alpha mask to PWDS Strike Orange (`#f97316`),
/// matching `assets/branding/PWDS-logo-orange.svg` so the publisher mark stays
/// crisp on dark-studio surfaces without modifying any file on disk.
fn brand_tinted_texture(
    ctx: &egui::Context,
    name: &str,
    png: &[u8],
    rgb_color: [u8; 3],
) -> Option<egui::TextureHandle> {
    let mut decoded = image::load_from_memory(png).ok()?.into_rgba8();
    for pixel in decoded.pixels_mut() {
        if pixel[3] > 0 {
            pixel[0] = rgb_color[0];
            pixel[1] = rgb_color[1];
            pixel[2] = rgb_color[2];
        }
    }
    let size = [decoded.width() as usize, decoded.height() as usize];
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw()),
        egui::TextureOptions::LINEAR,
    ))
}

pub(super) fn status_banner(ui: &mut egui::Ui, message: &str) {
    if message.starts_with("SYNTHETIC TEST DATA") {
        egui::Frame::default()
            .fill(theme::warn_fill())
            .stroke(egui::Stroke::new(1.0_f32, theme::warn()))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("SYNTHETIC TEST DATA")
                            .size(11.0)
                            .strong()
                            .color(theme::warn()),
                    );
                    if let Some(detail) = message
                        .strip_prefix("SYNTHETIC TEST DATA — ")
                        .or_else(|| message.strip_prefix("SYNTHETIC TEST DATA - "))
                    {
                        ui.label(RichText::new(detail).size(12.0).color(theme::text()));
                    }
                });
            });
        return;
    }

    let lower = message.to_ascii_lowercase();
    let is_error = lower.contains("could not")
        || lower.contains("not a readable")
        || lower.contains("stopped")
        || lower.contains("blocked")
        || lower.contains("check every line")
        || lower.contains("already imported")
        || lower.contains("enter a dollar")
        || lower.contains("cannot");
    let (border, bg, dot) = if is_error {
        (theme::danger(), theme::danger_fill(), theme::danger())
    } else {
        (theme::accent(), theme::accent_soft(), theme::accent())
    };
    egui::Frame::default()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .corner_radius(7)
        .inner_margin(egui::Margin::symmetric(12, 7))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("●").size(11.0).color(dot));
                ui.label(RichText::new(message).size(13.0).color(theme::text()));
            });
        });
}

/// Segmented Dark / Light / System control used in both the top studio bar and Data tab.
pub(super) fn theme_segmented_picker(ui: &mut egui::Ui, state: &mut AppState, compact: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let mut chosen = None;
        for pref in theme::ThemePref::ALL {
            let selected = state.theme_pref == pref;
            let min_size = if compact {
                egui::vec2(52.0, 26.0)
            } else {
                egui::vec2(78.0, 30.0)
            };
            let font_size = if compact { 12.0 } else { 13.5 };
            let text = RichText::new(pref.label()).size(font_size);
            let button = egui::Button::new(if selected {
                text.color(Color32::WHITE).strong()
            } else {
                text.color(theme::muted())
            })
            .fill(if selected {
                theme::accent_fill()
            } else {
                theme::surface_2()
            })
            .stroke(egui::Stroke::new(
                1.0_f32,
                if selected {
                    theme::accent()
                } else {
                    theme::border()
                },
            ))
            .corner_radius(6)
            .min_size(min_size);
            let hint = match pref {
                theme::ThemePref::Dark => "PWDS Strike Dark-Studio look (default)",
                theme::ThemePref::Light => "High-contrast daylight workspace",
                theme::ThemePref::System => "Follow operating-system light or dark preference",
            };
            if ui.add(button).on_hover_text(hint).clicked() && !selected {
                chosen = Some(pref);
            }
        }
        if let Some(pref) = chosen {
            if let Err(error) = state.dispatch(AppAction::SetTheme(pref)) {
                state.message = error;
            }
        }
    });
}

fn active_pwds_logo(state: &AppState) -> Option<&egui::TextureHandle> {
    if state.dark {
        state.pwds_orange_logo.as_ref().or(state.pwds_logo.as_ref())
    } else {
        state.pwds_logo.as_ref()
    }
}

fn launch_screen(ctx: &egui::Context, state: &AppState) {
    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(theme::bg()))
        .show(ctx, |ui| {
            ui.add_space(((ui.available_height() - 270.0) / 2.0).max(0.0));
            ui.vertical_centered(|ui| {
                if let Some(logo) = &state.dormouse_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(72.0, 72.0))));
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new("HungerStrike")
                        .size(30.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new("LOCAL KITCHEN STUDIO  ·  RECEIPTS  ·  PANTRY  ·  MEALS")
                        .size(11.5)
                        .strong()
                        .color(theme::accent()),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Opening your offline SQLite kitchen…")
                        .size(14.0)
                        .color(theme::muted()),
                );
                ui.add_space(36.0);
                ui.label(
                    RichText::new("CREATED BY")
                        .size(10.5)
                        .strong()
                        .color(theme::muted()),
                );
                ui.add_space(4.0);
                if let Some(logo) = active_pwds_logo(state) {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(84.0, 36.0))));
                } else {
                    ui.label(RichText::new("PWDS").strong().color(theme::accent()));
                }
            });
        });
}

fn about_window(ctx: &egui::Context, state: &mut AppState) {
    let dormouse_logo = state.dormouse_logo.clone();
    let pwds_logo = active_pwds_logo(state).cloned();
    egui::Window::new("About HungerStrike")
        .open(&mut state.show_about)
        .resizable(false)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                if let Some(logo) = &dormouse_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(56.0, 56.0))));
                }
                ui.add_space(6.0);
                ui.label(RichText::new("HungerStrike").size(23.0).strong());
                ui.label(
                    RichText::new(format!(
                        "Version {}  ·  PWDS Strike Suite",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(12.5)
                    .color(theme::accent()),
                );
                ui.label(
                    RichText::new("Your local-first kitchen assistant: from receipt to dinner.")
                        .size(13.0)
                        .color(theme::muted()),
                );
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(
                    RichText::new("CREATED BY")
                        .size(10.5)
                        .strong()
                        .color(theme::muted()),
                );
                if let Some(logo) = &pwds_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(84.0, 36.0))));
                } else {
                    ui.label("PWDS");
                }
                ui.hyperlink_to("prowebdevsolutions.com", "https://prowebdevsolutions.com");
                ui.add_space(8.0);
            });
            ui.separator();
            egui::CollapsingHeader::new("Credits and licenses")
                .id_salt("about_credits")
                .default_open(true)
                .show(ui, |ui| {
                    for line in [
                        "Receipt OCR: ocrs and rten by Robert Knight (MIT or Apache-2.0).",
                        "OCR models: ocrs text detection & recognition models (CC BY-SA 4.0).",
                        "3D food models: Poly Haven, by Oliver Harries and others (CC0).",
                        "Built in Rust with Bevy 0.18, egui 0.33 and SQLite (public domain).",
                    ] {
                        ui.label(RichText::new(line).size(12.0));
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "100% offline execution: no account, telemetry, cloud sync or paid API.",
                        )
                        .size(12.0)
                        .color(theme::muted()),
                    );
                });
        });
}

fn shortcuts_window(ctx: &egui::Context, state: &mut AppState) {
    egui::Window::new("Keyboard Shortcuts & Controls")
        .open(&mut state.show_shortcuts)
        .resizable(false)
        .collapsible(false)
        .default_width(400.0)
        .show(ctx, |ui| {
            section_eyebrow(ui, "WORKSPACE NAVIGATION");
            egui::Grid::new("shortcuts_nav_grid")
                .num_columns(2)
                .spacing(egui::vec2(18.0, 6.0))
                .show(ui, |ui| {
                    for (key, desc) in [
                        (
                            "1 – 5",
                            "Switch between Kitchen, Receipts, Meals, Spending, Data",
                        ),
                        ("T", "Toggle Dark Studio and Light daylight theme"),
                        ("F1 / ?", "Open or close this Keyboard Shortcuts window"),
                        ("Esc", "Close active modal or clear selected stock lot"),
                    ] {
                        pill_badge(ui, key, theme::accent_bright(), theme::accent_soft());
                        ui.label(RichText::new(desc).size(13.0));
                        ui.end_row();
                    }
                });
            ui.add_space(10.0);
            ui.separator();
            section_eyebrow(ui, "3D KITCHEN & INVENTORY");
            egui::Grid::new("shortcuts_kitchen_grid")
                .num_columns(2)
                .spacing(egui::vec2(18.0, 6.0))
                .show(ui, |ui| {
                    for (key, desc) in [
                        (
                            "Mouse Drag",
                            "Orbit 3D kitchen camera around active storage zone",
                        ),
                        ("Mouse Wheel", "Zoom 3D kitchen camera in or out"),
                        ("Arrow Keys", "Orbit and zoom camera via keyboard"),
                        (
                            "A / F / Z / P",
                            "Filter All stock, Fridge, Freezer, or Pantry",
                        ),
                        ("J / K", "Cycle next / previous stock lot in active zone"),
                        ("R", "Reset 3D camera orbit and zoom to default framing"),
                    ] {
                        pill_badge(ui, key, theme::accent_bright(), theme::accent_soft());
                        ui.label(RichText::new(desc).size(13.0));
                        ui.end_row();
                    }
                });
        });
}

fn handle_shortcuts(ctx: &egui::Context, state: &mut AppState) {
    if ctx.wants_keyboard_input() {
        // Still allow Escape to blur/close modals if pressed with no text consumption,
        // and F1 to toggle help.
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            state.show_shortcuts = !state.show_shortcuts;
        }
        return;
    }

    let mut nav_tab = None;
    let mut toggle_help = false;
    let mut toggle_theme = false;
    let mut pressed_escape = false;
    let mut zone_key = None;
    let mut reset_cam = false;
    let mut step_lot: i32 = 0;

    ctx.input(|i| {
        if i.key_pressed(egui::Key::Num1) {
            nav_tab = Some(Tab::Kitchen);
        } else if i.key_pressed(egui::Key::Num2) {
            nav_tab = Some(Tab::Receipt);
        } else if i.key_pressed(egui::Key::Num3) {
            nav_tab = Some(Tab::Meals);
        } else if i.key_pressed(egui::Key::Num4) {
            nav_tab = Some(Tab::Spending);
        } else if i.key_pressed(egui::Key::Num5) {
            nav_tab = Some(Tab::Data);
        }

        if i.key_pressed(egui::Key::F1) || i.key_pressed(egui::Key::Questionmark) {
            toggle_help = true;
        }
        if !i.modifiers.ctrl && !i.modifiers.alt && i.key_pressed(egui::Key::T) {
            toggle_theme = true;
        }
        if i.key_pressed(egui::Key::Escape) {
            pressed_escape = true;
        }

        if state.tab == Tab::Kitchen && !i.modifiers.ctrl && !i.modifiers.alt {
            if i.key_pressed(egui::Key::A) {
                zone_key = Some("all");
            } else if i.key_pressed(egui::Key::F) {
                zone_key = Some("fridge");
            } else if i.key_pressed(egui::Key::Z) {
                zone_key = Some("freezer");
            } else if i.key_pressed(egui::Key::P) {
                zone_key = Some("pantry");
            } else if i.key_pressed(egui::Key::R) {
                reset_cam = true;
            } else if i.key_pressed(egui::Key::J) {
                step_lot = 1;
            } else if i.key_pressed(egui::Key::K) {
                step_lot = -1;
            }
        }
    });

    if let Some(tab) = nav_tab {
        let _ = state.dispatch(AppAction::Navigate(tab));
    }
    if toggle_help {
        state.show_shortcuts = !state.show_shortcuts;
    }
    if toggle_theme {
        let next = if state.dark {
            theme::ThemePref::Light
        } else {
            theme::ThemePref::Dark
        };
        let _ = state.dispatch(AppAction::SetTheme(next));
    }
    if pressed_escape {
        if state.show_shortcuts {
            state.show_shortcuts = false;
        } else if state.show_about {
            state.show_about = false;
        } else if state.tab == Tab::Kitchen && !state.lot_id.is_empty() {
            state.lot_id.clear();
            state.scene_dirty = true;
        }
    }
    if let Some(zone) = zone_key {
        let _ = state.dispatch(AppAction::SelectZone(zone.into()));
    }
    if reset_cam {
        state.reset_camera();
    }
    if step_lot != 0 {
        kitchen::cycle_visible_lot(state, step_lot);
    }
}

fn theme_visuals(dark: bool) -> egui::Visuals {
    theme::set_dark(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = theme::bg();
    visuals.window_fill = theme::surface();
    visuals.window_stroke = egui::Stroke::new(1.0_f32, theme::border());
    visuals.extreme_bg_color = theme::field();
    visuals.faint_bg_color = theme::panel();
    visuals.override_text_color = Some(theme::text());
    visuals.hyperlink_color = theme::accent_bright();
    visuals.warn_fg_color = theme::warn();
    visuals.error_fg_color = theme::danger();
    visuals.selection.bg_fill = theme::accent_fill();
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    visuals.text_cursor.stroke = egui::Stroke::new(2.0_f32, theme::accent());

    visuals.widgets.noninteractive.bg_fill = theme::surface();
    visuals.widgets.noninteractive.weak_bg_fill = theme::panel();
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, theme::border());
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, theme::text());

    visuals.widgets.inactive.bg_fill = theme::surface_2();
    visuals.widgets.inactive.weak_bg_fill = theme::surface_2();
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, theme::border());
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, theme::text());

    visuals.widgets.hovered.bg_fill = theme::hover();
    visuals.widgets.hovered.weak_bg_fill = theme::hover();
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, theme::accent());
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, theme::text());

    visuals.widgets.active.bg_fill = theme::accent_fill();
    visuals.widgets.active.weak_bg_fill = theme::accent_fill();
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, theme::accent());
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.open.bg_fill = theme::surface_2();
    visuals.widgets.open.weak_bg_fill = theme::surface_2();
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, theme::accent());
    visuals
}

fn draw_studio_header(ctx: &egui::Context, state: &mut AppState) {
    let active_lots = state
        .snapshot
        .lots
        .iter()
        .filter(|lot| lot.quantity != "0")
        .count();
    let shopping_count = state.snapshot.shopping.len();
    let has_draft = state.draft.is_some() || state.ocr_running();
    let logo = state.dormouse_logo.clone();

    egui::TopBottomPanel::top("studio_header")
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::symmetric(14, 7)),
        )
        .show(ctx, |ui| {
            let bar_width = ui.available_width();
            let compact_bar = bar_width < 1240.0;
            let show_tab_badges = bar_width >= 1120.0;
            let tab_min_w = if compact_bar { 64.0 } else { 82.0 };

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(logo) = &logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(24.0, 24.0))));
                }
                ui.label(
                    RichText::new("HungerStrike")
                        .size(16.5)
                        .strong()
                        .color(theme::text()),
                );
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                ui.spacing_mut().item_spacing.x = 5.0;
                let tabs = [
                    (
                        "1",
                        "Kitchen",
                        Some(active_lots.to_string()),
                        Tab::Kitchen,
                        "3D kitchen & storage stock [1]",
                    ),
                    (
                        "2",
                        "Receipts",
                        if has_draft {
                            Some("DRAFT".into())
                        } else {
                            None
                        },
                        Tab::Receipt,
                        "Offline receipt OCR & line-by-line review [2]",
                    ),
                    (
                        "3",
                        "Meals",
                        if shopping_count > 0 {
                            Some(format!("{shopping_count} list"))
                        } else {
                            None
                        },
                        Tab::Meals,
                        "Recipes from current stock & shopping list [3]",
                    ),
                    (
                        "4",
                        "Spending",
                        None,
                        Tab::Spending,
                        "Cash allocation, food cost & budgets [4]",
                    ),
                    (
                        "5",
                        "Data",
                        None,
                        Tab::Data,
                        "Theme, portable JSON backups & audit trail [5]",
                    ),
                ];

                for (key, label, badge, tab, hint) in tabs {
                    let selected = state.tab == tab;
                    let display = match badge.filter(|_| show_tab_badges) {
                        Some(b) => format!("{key}  {label} · {b}"),
                        None => format!("{key}  {label}"),
                    };
                    let text = RichText::new(display).size(13.5);
                    let text = if selected {
                        text.color(Color32::WHITE).strong()
                    } else {
                        text.color(theme::text())
                    };
                    let button = egui::Button::new(text)
                        .fill(if selected {
                            theme::accent_fill()
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if selected {
                            egui::Stroke::new(1.0_f32, theme::accent())
                        } else {
                            egui::Stroke::NONE
                        })
                        .corner_radius(7)
                        .min_size(egui::vec2(tab_min_w, 30.0));
                    if ui.add(button).on_hover_text(hint).clicked() {
                        let _ = state.dispatch(AppAction::Navigate(tab));
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if secondary_button(ui, true, "About").clicked() {
                        state.show_about = true;
                    }
                    if secondary_button(ui, true, "?")
                        .on_hover_text("Keyboard shortcuts & 3D controls [F1 / ?]")
                        .clicked()
                    {
                        state.show_shortcuts = !state.show_shortcuts;
                    }
                    theme_segmented_picker(ui, state, true);
                    if !compact_bar {
                        pill_badge(
                            ui,
                            "LOCAL SQLITE · OFFLINE",
                            theme::muted(),
                            theme::surface(),
                        );
                    }
                    if state.synthetic_banner {
                        pill_badge(ui, "SYNTHETIC TEST DATA", theme::warn(), theme::warn_fill());
                    }
                });
            });
        });
}

pub fn draw(ctx: &egui::Context, state: &mut AppState) {
    theme::set_dark(state.dark);
    if state.style_ready && state.applied_dark != Some(state.dark) {
        let mut style = (*ctx.style()).clone();
        style.visuals = theme_visuals(state.dark);
        ctx.set_style(style);
        state.applied_dark = Some(state.dark);
    }
    if !state.style_ready {
        state.dormouse_logo = brand_texture(
            ctx,
            "HungerStrike pantry mark",
            include_bytes!("../../assets/branding/HungerStrike-geometric.png"),
        );
        state.pwds_logo = brand_texture(
            ctx,
            "PWDS original mark",
            include_bytes!("../../assets/branding/PWDS-logo.png"),
        );
        state.pwds_orange_logo = brand_tinted_texture(
            ctx,
            "PWDS Strike orange mark",
            include_bytes!("../../assets/branding/PWDS-logo.png"),
            [249, 115, 22],
        );

        let mut heading_family = egui::FontFamily::Proportional;
        if let Some((regular, medium)) = crate::platform::load_ui_fonts() {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "System Sans".into(),
                Arc::new(egui::FontData::from_owned(regular)),
            );
            fonts.font_data.insert(
                "System Sans Medium".into(),
                Arc::new(egui::FontData::from_owned(medium)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "System Sans".into());
            heading_family = egui::FontFamily::Name("Interface Medium".into());
            fonts.families.insert(
                heading_family.clone(),
                vec!["System Sans Medium".into(), "System Sans".into()],
            );
            ctx.set_fonts(fonts);
        }
        let mut style = (*ctx.style()).clone();
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(14.0, heading_family.clone()),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::new(22.0, heading_family),
        );
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.5));
        style.spacing.item_spacing = egui::vec2(8.0, 9.0);
        style.spacing.button_padding = egui::vec2(11.0, 6.0);
        style.visuals = theme_visuals(state.dark);
        ctx.set_style(style);
        state.applied_dark = Some(state.dark);
        state.style_ready = true;
        launch_screen(ctx, state);
        return;
    }
    if state.hold_launch_for_capture {
        launch_screen(ctx, state);
        return;
    }
    if !state.startup_complete {
        if state.scene_dirty {
            launch_screen(ctx, state);
            return;
        }
        state.startup_complete = true;
    }

    handle_shortcuts(ctx, state);
    draw_studio_header(ctx, state);

    match state.tab {
        Tab::Kitchen => kitchen::draw_workspace(ctx, state),
        Tab::Receipt => receipt::draw_workspace(ctx, state),
        Tab::Meals => meals::draw_workspace(ctx, state),
        Tab::Spending => spending::draw_workspace(ctx, state),
        Tab::Data => data::draw_workspace(ctx, state),
    }

    if state.show_about {
        about_window(ctx, state);
    }
    if state.show_shortcuts {
        shortcuts_window(ctx, state);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        days_until_expiry, expiry_before_planning_date, meals::effective_selected_meal,
        parse_budget_dollars, parse_money,
    };
    use crate::MealFilter;
    use hungerstrike_core::MealSuggestion;

    #[test]
    fn default_and_explicit_meal_selection_use_visible_recipe() {
        let meal = |id: &str, available| MealSuggestion {
            id: id.into(),
            name: id.into(),
            servings: 1,
            steps: vec![],
            available,
            stock_coverage_percent: if available { 100 } else { 50 },
            estimate_cents: None,
            estimate_status: String::new(),
            ingredients: vec![],
            consumption: vec![],
            soon_expiring: vec![],
            expiry_unknown: true,
        };
        let suggestions = [
            meal("egg-and-spinach", true),
            meal("spinach-pasta", true),
            meal("tomato-pasta", false),
        ];
        let selected = |filter, id| {
            effective_selected_meal(&suggestions, filter, id).map(|meal| meal.id.as_str())
        };

        assert_eq!(selected(MealFilter::CookNow, None), Some("egg-and-spinach"));
        assert_eq!(
            selected(MealFilter::CookNow, Some("spinach-pasta")),
            Some("spinach-pasta")
        );
        assert_eq!(
            selected(MealFilter::CookNow, Some("tomato-pasta")),
            Some("egg-and-spinach")
        );
        assert_eq!(selected(MealFilter::PlanNext, None), Some("tomato-pasta"));
    }

    #[test]
    fn kitchen_expiry_cue_uses_the_same_planning_date_boundary() {
        assert!(expiry_before_planning_date(
            Some("2026-10-03"),
            "2026-10-04"
        ));
        assert!(!expiry_before_planning_date(
            Some("2026-10-04"),
            "2026-10-04"
        ));
        assert_eq!(days_until_expiry(Some("2026-10-06"), "2026-10-04"), Some(2));
        assert!(!expiry_before_planning_date(None, "2026-10-04"));
        assert!(!expiry_before_planning_date(Some("unknown"), "2026-10-04"));
        assert!(!expiry_before_planning_date(Some("2026-10-03"), "bad date"));
    }

    #[test]
    fn budget_and_signed_dollar_inputs_convert_to_exact_integer_cents() {
        assert_eq!(parse_budget_dollars("$40.00"), Some(4_000));
        assert_eq!(parse_budget_dollars("12.3"), Some(1_230));
        assert_eq!(parse_budget_dollars("0.01"), Some(1));
        assert_eq!(parse_budget_dollars("$1,000"), Some(100_000));
        assert_eq!(parse_budget_dollars("$1,00"), None);
        assert_eq!(parse_budget_dollars("5.999"), None);
        assert_eq!(parse_budget_dollars("-2.00"), None);
        assert_eq!(parse_budget_dollars("1000000.01"), None);
        assert_eq!(parse_money("-$1.89"), Some(-189));
        assert_eq!(parse_money("4.29"), Some(429));
    }
}
