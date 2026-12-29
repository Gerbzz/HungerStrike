mod data;
pub(super) mod icons;
mod kitchen;
mod meals;
mod receipt;
mod spending;

use std::sync::Arc;

use bevy_egui::egui::{self, Color32, FontFamily, FontId, RichText, Stroke};

use crate::theme;
use crate::{AppAction, AppState, Tab};

pub(super) const CATEGORIES: &[(&str, &str)] = &[
    ("food.produce", "Food · produce"),
    ("food.dairy", "Food · dairy & eggs"),
    ("food.meat", "Food · meat & fish"),
    ("food.pantry", "Food · pantry"),
    ("food.beverage", "Food · drinks"),
    ("food.frozen", "Food · frozen"),
    ("food.other", "Food · other"),
    ("household.cleaning", "Household · cleaning"),
    ("household.paper", "Household · paper"),
    ("household.other", "Household · other"),
];

pub(super) fn category_label(category: &str) -> String {
    CATEGORIES
        .iter()
        .find(|(value, _)| *value == category)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| {
            if category == "unclassified" {
                "Choose a category".into()
            } else {
                category.to_string()
            }
        })
}

pub(super) fn category_picker(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    category: &mut String,
    width: f32,
) -> bool {
    let before = category.clone();
    egui::ComboBox::from_id_salt(id)
        .selected_text(category_label(category))
        .width(width)
        .show_ui(ui, |ui| {
            for (value, label) in CATEGORIES {
                ui.selectable_value(category, (*value).to_string(), *label);
            }
        });
    *category != before
}

pub(super) fn semibold_family() -> FontFamily {
    FontFamily::Name("SemiBold".into())
}

pub(super) fn bold_family() -> FontFamily {
    FontFamily::Name("Bold".into())
}

pub(super) fn semibold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, semibold_family()))
        .color(color)
}

pub(super) fn bold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, bold_family()))
        .color(color)
}

/// Tabular monospace text for currency, quantities, dates, counts, and receipt IDs.
pub(super) fn mono_num(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Monospace))
        .color(color)
}

pub(super) fn page_heading(ui: &mut egui::Ui, text: &str) {
    ui.label(bold_text(text, theme::TYPE_DISPLAY, theme::text()));
}

pub(super) fn section_heading(ui: &mut egui::Ui, text: &str) {
    ui.label(semibold_text(text, theme::TYPE_TITLE, theme::text()));
}

/// Subtle 1px hairline divider inside cards and rails.
pub(super) fn hairline_divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.0), 9.0),
        egui::Sense::hover(),
    );
    let y = rect.center().y;
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        Stroke::new(1.0_f32, theme::border_subtle()),
    );
}

/// Elevated rounded studio card container with subtle offset shadow and crisp 1px border.
pub(super) fn studio_card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .shadow(theme::card_shadow())
        .corner_radius(10)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

/// Borderless recessed surface for empty states and standalone inset notices
/// (never used to nest bordered cards inside another card).
pub(super) fn inset_strip<R>(
    ui: &mut egui::Ui,
    fill: Color32,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::Frame::default()
        .fill(fill)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

pub(super) fn pill_badge(ui: &mut egui::Ui, label: &str, fg: Color32, bg: Color32) {
    egui::Frame::default()
        .fill(bg)
        .corner_radius(5)
        .inner_margin(egui::Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(semibold_text(label, theme::TYPE_MICRO, fg));
        });
}

/// High-contrast custom studio progress bar with external label header above a crisp 8px track.
/// Eliminates illegible light-on-bright text overlays and fill-boundary split text.
pub(super) fn studio_progress_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    fill_color: Color32,
    left_label: &str,
    right_label: &str,
) {
    let clamped = fraction.clamp(0.0, 1.0);
    ui.horizontal(|ui| {
        ui.label(semibold_text(left_label, theme::TYPE_META, theme::text()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(mono_num(right_label, theme::TYPE_META, theme::text()));
        });
    });
    ui.add_space(3.0);
    let desired = egui::vec2(ui.available_width().max(60.0), 8.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    ui.painter().rect(
        rect,
        4.0,
        theme::field(),
        Stroke::new(1.0_f32, theme::border_subtle()),
        egui::StrokeKind::Inside,
    );
    if clamped > 0.005 {
        let fill_w = (rect.width() * clamped).max(6.0).min(rect.width());
        let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height()));
        ui.painter().rect_filled(fill_rect, 4.0, fill_color);
    }
}

/// Compact 6px rounded coverage bar without text overlay (used on meal cards & freshness cues).
pub(super) fn studio_thin_bar(ui: &mut egui::Ui, fraction: f32, fill_color: Color32) {
    let clamped = fraction.clamp(0.0, 1.0);
    let desired = egui::vec2(ui.available_width().max(40.0), 6.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    ui.painter().rect_filled(rect, 3.0, theme::field());
    if clamped > 0.005 {
        let fill_w = (rect.width() * clamped).max(5.0).min(rect.width());
        let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height()));
        ui.painter().rect_filled(fill_rect, 3.0, fill_color);
    }
}

/// Render a disabled button without egui's double-dimming so text stays >= 4.5:1 WCAG AA
/// and `.on_hover_text()` still explains why the control is unavailable.
fn disabled_button(ui: &mut egui::Ui, label: &str, min_height: f32) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(semibold_text(
            label,
            theme::TYPE_BODY,
            theme::disabled_text(),
        ))
        .fill(theme::panel())
        .stroke(Stroke::new(1.0_f32, theme::border_subtle()))
        .corner_radius(7)
        .min_size(egui::vec2(0.0, min_height))
        .sense(egui::Sense::hover()),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, false, label));
    resp
}

pub(super) fn primary_cta(
    ui: &mut egui::Ui,
    enabled: bool,
    label: impl Into<String>,
) -> egui::Response {
    let label = label.into();
    if !enabled {
        return disabled_button(ui, &label, 32.0);
    }
    ui.add(
        egui::Button::new(semibold_text(&label, theme::TYPE_BODY, theme::cta_ink()))
            .fill(theme::cta_fill())
            .stroke(Stroke::new(1.0_f32, theme::accent()))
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
    if !enabled {
        return disabled_button(ui, &label, 30.0);
    }
    ui.add(
        egui::Button::new(semibold_text(&label, theme::TYPE_BODY, theme::text()))
            .fill(theme::surface_2())
            .stroke(Stroke::new(1.0_f32, theme::border()))
            .corner_radius(7)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}

pub(super) fn danger_button(
    ui: &mut egui::Ui,
    enabled: bool,
    label: impl Into<String>,
) -> egui::Response {
    let label = label.into();
    if !enabled {
        return disabled_button(ui, &label, 30.0);
    }
    ui.add(
        egui::Button::new(semibold_text(&label, theme::TYPE_BODY, theme::danger()))
            .fill(theme::danger_fill())
            .stroke(Stroke::new(1.0_f32, theme::danger()))
            .corner_radius(7)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}

/// Crisp vector-icon + text button (zero Unicode glyphs).
pub(super) fn icon_text_button(
    ui: &mut egui::Ui,
    enabled: bool,
    icon: icons::Icon,
    label: &str,
) -> egui::Response {
    let font = FontId::new(theme::TYPE_META, semibold_family());
    let fg = if enabled {
        theme::text()
    } else {
        theme::disabled_text()
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let icon_size = 13.0_f32;
    let pad_x = 9.0_f32;
    let gap = 5.0_f32;
    let desired = egui::vec2(pad_x * 2.0 + icon_size + gap + galley.size().x, 28.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let focused = enabled && response.has_focus();
        let fill = if !enabled {
            theme::panel()
        } else if response.is_pointer_button_down_on() {
            theme::accent_soft()
        } else if hovered {
            theme::hover()
        } else {
            theme::surface_2()
        };
        let border = if !enabled {
            theme::border_subtle()
        } else if focused || hovered {
            theme::accent()
        } else {
            theme::border()
        };
        ui.painter().rect(
            rect,
            7.0,
            fill,
            Stroke::new(if focused { 1.5_f32 } else { 1.0_f32 }, border),
            egui::StrokeKind::Inside,
        );
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + pad_x + icon_size * 0.5, rect.center().y),
            egui::vec2(icon_size, icon_size),
        );
        icons::paint(ui.painter(), icon_rect, icon, fg);
        let text_pos = egui::pos2(
            icon_rect.right() + gap,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, fg);
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Square compact vector-icon button (for Zoom +/-, Shortcuts, Copy, etc.).
pub(super) fn icon_only_button(
    ui: &mut egui::Ui,
    enabled: bool,
    icon: icons::Icon,
    accessible_label: &str,
) -> egui::Response {
    let fg = if enabled {
        theme::text()
    } else {
        theme::disabled_text()
    };
    let desired = egui::vec2(30.0, 28.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, accessible_label)
    });
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let focused = enabled && response.has_focus();
        let fill = if !enabled {
            theme::panel()
        } else if response.is_pointer_button_down_on() {
            theme::accent_soft()
        } else if hovered {
            theme::hover()
        } else {
            theme::surface_2()
        };
        let border = if !enabled {
            theme::border_subtle()
        } else if focused || hovered {
            theme::accent()
        } else {
            theme::border()
        };
        ui.painter().rect(
            rect,
            7.0,
            fill,
            Stroke::new(if focused { 1.5_f32 } else { 1.0_f32 }, border),
            egui::StrokeKind::Inside,
        );
        let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0));
        icons::paint(ui.painter(), icon_rect, icon, fg);
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub(super) fn kv_row(ui: &mut egui::Ui, label: &str, value: String) {
    kv_row_styled(ui, label, value, true);
}

pub(super) fn kv_row_styled(ui: &mut egui::Ui, label: &str, value: String, tabular: bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::TYPE_BODY)
                .color(theme::muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let text = if tabular {
                mono_num(value, theme::TYPE_META, theme::text())
            } else {
                semibold_text(value, theme::TYPE_BODY, theme::text())
            };
            ui.label(text);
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

pub(super) fn plural(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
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
            .stroke(Stroke::new(1.0_f32, theme::warn()))
            .corner_radius(7)
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    icons::inline(ui, icons::Icon::Info, 13.0, theme::warn());
                    ui.label(semibold_text(
                        "SYNTHETIC TEST DATA",
                        theme::TYPE_MICRO,
                        theme::warn(),
                    ));
                    if let Some(detail) = message
                        .strip_prefix("SYNTHETIC TEST DATA — ")
                        .or_else(|| message.strip_prefix("SYNTHETIC TEST DATA - "))
                    {
                        ui.label(
                            RichText::new(detail)
                                .size(theme::TYPE_META)
                                .color(theme::text()),
                        );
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
        || lower.contains("enter an item")
        || lower.contains("cannot");
    let (border, bg, icon, icon_color) = if is_error {
        (
            theme::danger(),
            theme::danger_fill(),
            icons::Icon::Alert,
            theme::danger(),
        )
    } else {
        (
            theme::accent(),
            theme::accent_soft(),
            icons::Icon::Check,
            theme::accent_bright(),
        )
    };
    egui::Frame::default()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(7)
        .inner_margin(egui::Margin::symmetric(11, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                icons::inline(ui, icon, 13.0, icon_color);
                ui.label(
                    RichText::new(message)
                        .size(theme::TYPE_META)
                        .color(theme::text()),
                );
            });
        });
}

/// Unified segmented Dark | Light | System control.
/// Always renders left-to-right regardless of parent layout direction.
pub(super) fn theme_segmented_picker(ui: &mut egui::Ui, state: &mut AppState, compact: bool) {
    let seg_w = if compact { 52.0 } else { 78.0 };
    let seg_h = if compact { 24.0 } else { 28.0 };
    let font_size = if compact {
        theme::TYPE_META
    } else {
        theme::TYPE_BODY
    };
    let track_w = seg_w * 3.0 + 12.0;

    egui::Frame::default()
        .fill(theme::field())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .corner_radius(7)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(track_w, seg_h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let mut chosen = None;
                    for pref in theme::ThemePref::ALL {
                        let selected = state.theme_pref == pref;
                        let fg = if selected {
                            Color32::WHITE
                        } else {
                            theme::muted()
                        };
                        let button = egui::Button::new(semibold_text(pref.label(), font_size, fg))
                            .fill(if selected {
                                theme::accent_fill()
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if selected {
                                Stroke::new(1.0_f32, theme::accent())
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(5)
                            .min_size(egui::vec2(seg_w, seg_h));
                        let hint = match pref {
                            theme::ThemePref::Dark => "Warm Dark Studio palette (default)",
                            theme::ThemePref::Light => "High-contrast daylight linen palette",
                            theme::ThemePref::System => "Follow operating-system preference",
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
                },
            );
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
    // Launch screen may run on Frame 1 before `ctx.set_fonts()` activates custom named
    // families on Frame 2, so it strictly uses built-in `Proportional` family.
    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(theme::bg()))
        .show(ctx, |ui| {
            ui.add_space(((ui.available_height() - 250.0) / 2.0).max(0.0));
            ui.vertical_centered(|ui| {
                if let Some(logo) = &state.dormouse_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(72.0, 72.0))));
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new("HungerStrike")
                        .size(28.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Opening your offline SQLite kitchen…")
                        .size(theme::TYPE_BODY)
                        .color(theme::muted()),
                );
                ui.add_space(36.0);
                ui.label(
                    RichText::new("CREATED BY")
                        .size(theme::TYPE_MICRO)
                        .strong()
                        .color(theme::muted()),
                );
                ui.add_space(4.0);
                if let Some(logo) = active_pwds_logo(state) {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(84.0, 36.0))));
                } else {
                    ui.label(
                        RichText::new("PWDS")
                            .size(theme::TYPE_BODY)
                            .strong()
                            .color(theme::accent()),
                    );
                }
            });
        });
}

fn draw_modal_scrim(ctx: &egui::Context, state: &mut AppState) {
    let screen = ctx.content_rect();
    egui::Area::new("modal_backdrop_scrim".into())
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(rect, 0.0, theme::modal_scrim());
            if response.clicked() {
                state.show_about = false;
                state.show_shortcuts = false;
            }
        });
}

fn about_window(ctx: &egui::Context, state: &mut AppState) {
    let dormouse_logo = state.dormouse_logo.clone();
    let pwds_logo = active_pwds_logo(state).cloned();
    let frame = egui::Frame::window(&ctx.style())
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .shadow(theme::modal_shadow())
        .corner_radius(12)
        .inner_margin(egui::Margin::same(18));
    egui::Window::new("About HungerStrike")
        .open(&mut state.show_about)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(frame)
        .resizable(false)
        .collapsible(false)
        .default_width(390.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                if let Some(logo) = &dormouse_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(56.0, 56.0))));
                }
                ui.add_space(6.0);
                ui.label(bold_text("HungerStrike", theme::TYPE_DISPLAY, theme::text()));
                ui.label(semibold_text(
                    format!("Version {}  ·  PWDS Strike Suite", env!("CARGO_PKG_VERSION")),
                    theme::TYPE_META,
                    theme::accent_bright(),
                ));
                ui.label(
                    RichText::new("Your local-first kitchen assistant: from receipt to dinner.")
                        .size(theme::TYPE_BODY)
                        .color(theme::muted()),
                );
                ui.add_space(10.0);
                hairline_divider(ui);
                ui.add_space(4.0);
                ui.label(semibold_text(
                    "Created by",
                    theme::TYPE_MICRO,
                    theme::muted(),
                ));
                if let Some(logo) = &pwds_logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(84.0, 36.0))));
                } else {
                    ui.label(semibold_text("PWDS", theme::TYPE_BODY, theme::text()));
                }
                ui.hyperlink_to("prowebdevsolutions.com", "https://prowebdevsolutions.com");
                ui.add_space(6.0);
            });
            hairline_divider(ui);
            egui::CollapsingHeader::new("Credits and licenses")
                .id_salt("about_credits")
                .default_open(true)
                .show(ui, |ui| {
                    for line in [
                        "Receipt OCR: ocrs and rten by Robert Knight (MIT or Apache-2.0).",
                        "OCR models: ocrs text detection & recognition models (CC BY-SA 4.0).",
                        "3D food models: Poly Haven, by Oliver Harries and others (CC0).",
                        "Typography: Source Sans 3 & JetBrains Mono (SIL OFL 1.1).",
                        "Built in Rust with Bevy 0.18, egui 0.33 and SQLite (public domain).",
                    ] {
                        ui.label(
                            RichText::new(line)
                                .size(theme::TYPE_META)
                                .color(theme::text()),
                        );
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "100% offline execution: no account, telemetry, cloud sync or paid API.",
                        )
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                    );
                });
            ui.add_space(6.0);
        });
}

fn shortcuts_window(ctx: &egui::Context, state: &mut AppState) {
    let frame = egui::Frame::window(&ctx.style())
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .shadow(theme::modal_shadow())
        .corner_radius(12)
        .inner_margin(egui::Margin::same(18));
    egui::Window::new("Keyboard Shortcuts & Controls")
        .open(&mut state.show_shortcuts)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(frame)
        .resizable(false)
        .collapsible(false)
        .default_width(430.0)
        .show(ctx, |ui| {
            section_heading(ui, "Workspace navigation");
            ui.add_space(4.0);
            egui::Grid::new("shortcuts_nav_grid")
                .num_columns(2)
                .spacing(egui::vec2(16.0, 6.0))
                .show(ui, |ui| {
                    for (key, desc) in [
                        (
                            "1 - 5",
                            "Switch between Kitchen, Receipts, Meals, Spending, Data",
                        ),
                        ("T", "Toggle Dark Studio and Light daylight theme"),
                        ("F1 / ?", "Open or close this Keyboard Shortcuts window"),
                        (
                            "Esc",
                            "Close active modal, blur focused field, or clear selection",
                        ),
                    ] {
                        pill_badge(ui, key, theme::accent_bright(), theme::accent_soft());
                        ui.label(
                            RichText::new(desc)
                                .size(theme::TYPE_BODY)
                                .color(theme::text()),
                        );
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            hairline_divider(ui);
            ui.add_space(4.0);
            section_heading(ui, "3D kitchen & inventory");
            ui.add_space(4.0);
            egui::Grid::new("shortcuts_kitchen_grid")
                .num_columns(2)
                .spacing(egui::vec2(16.0, 6.0))
                .show(ui, |ui| {
                    for (key, desc) in [
                        (
                            "Mouse Drag",
                            "Orbit 3D kitchen camera around active storage zone",
                        ),
                        ("Mouse Wheel", "Zoom 3D kitchen camera in or out"),
                        ("Arrow Keys", "Orbit and zoom camera on the Kitchen tab"),
                        (
                            "A / F / Z / P",
                            "Filter All stock, Fridge, Freezer, or Pantry",
                        ),
                        ("J / K", "Cycle next / previous stock lot in active zone"),
                        ("R", "Reset 3D camera orbit and zoom to default framing"),
                    ] {
                        pill_badge(ui, key, theme::accent_bright(), theme::accent_soft());
                        ui.label(
                            RichText::new(desc)
                                .size(theme::TYPE_BODY)
                                .color(theme::text()),
                        );
                        ui.end_row();
                    }
                });
            ui.add_space(6.0);
        });
}

fn dismiss_escape(ctx: &egui::Context, state: &mut AppState, focused_input: bool) {
    if focused_input {
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
    }
    if state.show_shortcuts {
        state.show_shortcuts = false;
    } else if state.show_about {
        state.show_about = false;
    } else if state.pending_discard_lot.is_some() {
        state.pending_discard_lot = None;
    } else if state.pending_cook_recipe.is_some() {
        state.pending_cook_recipe = None;
    } else if state.confirm_clear_shopping {
        state.confirm_clear_shopping = false;
    } else if !focused_input && state.tab == Tab::Kitchen && !state.lot_id.is_empty() {
        state.lot_id.clear();
        state.scene_dirty = true;
    }
}

pub(crate) fn handle_shortcuts(ctx: &egui::Context, state: &mut AppState) {
    if ctx.wants_keyboard_input() {
        let (f1, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F1),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if f1 {
            state.show_shortcuts = !state.show_shortcuts;
        }
        if esc {
            dismiss_escape(ctx, state, true);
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
        if state.show_shortcuts {
            state.show_about = false;
        }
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
        dismiss_escape(ctx, state, false);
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

pub(crate) fn theme_visuals(dark: bool) -> egui::Visuals {
    theme::set_dark(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = theme::bg();
    visuals.window_fill = theme::surface();
    visuals.window_stroke = Stroke::new(1.0_f32, theme::border());
    visuals.window_shadow = theme::modal_shadow();
    visuals.popup_shadow = theme::card_shadow();
    visuals.extreme_bg_color = theme::field();
    visuals.faint_bg_color = theme::panel();
    visuals.override_text_color = Some(theme::text());
    visuals.hyperlink_color = theme::accent_bright();
    visuals.warn_fg_color = theme::warn();
    visuals.error_fg_color = theme::danger();
    visuals.selection.bg_fill = theme::selection_bg();
    visuals.selection.stroke = Stroke::new(1.5_f32, theme::accent());
    visuals.text_cursor.stroke = Stroke::new(2.0_f32, theme::accent());

    visuals.widgets.noninteractive.bg_fill = theme::surface();
    visuals.widgets.noninteractive.weak_bg_fill = theme::panel();
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, theme::border());
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, theme::text());

    visuals.widgets.inactive.bg_fill = theme::surface_2();
    visuals.widgets.inactive.weak_bg_fill = theme::surface_2();
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, theme::border());
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, theme::text());

    visuals.widgets.hovered.bg_fill = theme::hover();
    visuals.widgets.hovered.weak_bg_fill = theme::hover();
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, theme::accent());
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, theme::text());

    // CRITICAL: egui::Visuals::strong_text_color() reads widgets.active.fg_stroke.color.
    // Keeping fg_stroke at theme::text() and bg_fill at theme::accent_soft() ensures both
    // .strong() text and pressed native widgets maintain >= 10:1 contrast in Light AND Dark modes.
    visuals.widgets.active.bg_fill = theme::accent_soft();
    visuals.widgets.active.weak_bg_fill = theme::accent_soft();
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, theme::accent());
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, theme::text());

    visuals.widgets.open.bg_fill = theme::surface_2();
    visuals.widgets.open.weak_bg_fill = theme::surface_2();
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, theme::accent());
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, theme::text());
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
                .fill(theme::chrome())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::symmetric(14, 7)),
        )
        .show(ctx, |ui| {
            let bar_width = ui.available_width();
            let wide_bar = bar_width >= 1260.0;
            let show_segmented_theme = bar_width >= 1140.0;
            let tab_min_w = if wide_bar { 82.0 } else { 62.0 };

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(logo) = &logo {
                    ui.add(egui::Image::new((logo.id(), egui::vec2(22.0, 22.0))));
                }
                ui.label(bold_text("HungerStrike", theme::TYPE_TITLE, theme::text()));
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(2.0);

                ui.spacing_mut().item_spacing.x = 4.0;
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
                            Some(format!("{shopping_count}"))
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
                    let display = match badge.filter(|_| wide_bar) {
                        Some(b) => format!("{key} {label} · {b}"),
                        None => format!("{key} {label}"),
                    };
                    let text = semibold_text(
                        display,
                        theme::TYPE_BODY,
                        if selected {
                            Color32::WHITE
                        } else {
                            theme::text()
                        },
                    );
                    let button = egui::Button::new(text)
                        .fill(if selected {
                            theme::accent_fill()
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if selected {
                            Stroke::new(1.0_f32, theme::accent())
                        } else {
                            Stroke::NONE
                        })
                        .corner_radius(7)
                        .min_size(egui::vec2(tab_min_w, 28.0));
                    if ui.add(button).on_hover_text(hint).clicked() {
                        let _ = state.dispatch(AppAction::Navigate(tab));
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if secondary_button(ui, true, "About").clicked() {
                        state.show_about = true;
                        state.show_shortcuts = false;
                    }
                    if icon_only_button(ui, true, icons::Icon::Keyboard, "Keyboard shortcuts")
                        .on_hover_text("Keyboard shortcuts & 3D controls [F1 / ?]")
                        .clicked()
                    {
                        state.show_shortcuts = !state.show_shortcuts;
                        if state.show_shortcuts {
                            state.show_about = false;
                        }
                    }
                    if show_segmented_theme {
                        theme_segmented_picker(ui, state, true);
                    } else {
                        let next_pref = match state.theme_pref {
                            theme::ThemePref::Dark => theme::ThemePref::Light,
                            theme::ThemePref::Light => theme::ThemePref::System,
                            theme::ThemePref::System => theme::ThemePref::Dark,
                        };
                        if secondary_button(ui, true, state.theme_pref.label())
                            .on_hover_text(format!(
                                "Theme: {} (click to switch to {}, or press T)",
                                state.theme_pref.label(),
                                next_pref.label()
                            ))
                            .clicked()
                        {
                            if let Err(error) = state.dispatch(AppAction::SetTheme(next_pref)) {
                                state.message = error;
                            }
                        }
                    }
                    if state.synthetic_banner && wide_bar {
                        pill_badge(ui, "SYNTHETIC DATA", theme::warn(), theme::warn_fill());
                    }
                });
            });
        });
}

fn load_bundled_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "SourceSans3-Regular".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/SourceSans3-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "SourceSans3-Semibold".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/SourceSans3-Semibold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "SourceSans3-Bold".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/SourceSans3-Bold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "JetBrainsMono-Regular".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "SourceSans3-Regular".into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "JetBrainsMono-Regular".into());
    fonts.families.insert(
        semibold_family(),
        vec!["SourceSans3-Semibold".into(), "SourceSans3-Regular".into()],
    );
    fonts.families.insert(
        bold_family(),
        vec![
            "SourceSans3-Bold".into(),
            "SourceSans3-Semibold".into(),
            "SourceSans3-Regular".into(),
        ],
    );
    ctx.set_fonts(fonts);
}

pub fn draw(ctx: &egui::Context, state: &mut AppState) {
    theme::set_dark(state.dark);
    if state.applied_ui_scale != Some(state.ui_scale) {
        ctx.set_zoom_factor(state.ui_scale);
        state.applied_ui_scale = Some(state.ui_scale);
    }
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

        load_bundled_fonts(ctx);
        let mut style = (*ctx.style()).clone();
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::proportional(theme::TYPE_BODY),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(theme::TYPE_BODY, semibold_family()),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(theme::TYPE_DISPLAY, bold_family()),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            FontId::proportional(theme::TYPE_META),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            FontId::monospace(theme::TYPE_META),
        );
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.visuals = theme_visuals(state.dark);
        ctx.set_style(style);
        ctx.request_repaint();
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

    if state.show_about || state.show_shortcuts {
        draw_modal_scrim(ctx, state);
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
        parse_budget_dollars, parse_money, theme_visuals,
    };
    use crate::{theme, MealFilter};
    use hungerstrike_core::MealSuggestion;

    #[test]
    fn strong_text_color_and_selection_visuals_meet_wcag_in_both_themes() {
        let light = theme_visuals(false);
        assert_eq!(light.strong_text_color(), theme::LIGHT_TEXT);
        assert_ne!(light.strong_text_color(), bevy_egui::egui::Color32::WHITE);
        assert!(
            theme::contrast_ratio(theme::LIGHT_TEXT, light.selection.bg_fill) >= 7.0,
            "Light selection text contrast: {:.2}",
            theme::contrast_ratio(theme::LIGHT_TEXT, light.selection.bg_fill)
        );
        assert!(
            theme::contrast_ratio(light.selection.stroke.color, light.selection.bg_fill) >= 4.5,
            "Light selection stroke contrast: {:.2}",
            theme::contrast_ratio(light.selection.stroke.color, light.selection.bg_fill)
        );

        let dark = theme_visuals(true);
        assert_eq!(dark.strong_text_color(), theme::DARK_TEXT);
        assert!(
            theme::contrast_ratio(theme::DARK_TEXT, dark.selection.bg_fill) >= 7.0,
            "Dark selection text contrast: {:.2}",
            theme::contrast_ratio(theme::DARK_TEXT, dark.selection.bg_fill)
        );
        assert!(
            theme::contrast_ratio(dark.selection.stroke.color, dark.selection.bg_fill) >= 4.5,
            "Dark selection stroke contrast: {:.2}",
            theme::contrast_ratio(dark.selection.stroke.color, dark.selection.bg_fill)
        );
    }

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
