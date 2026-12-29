use std::io::Write;
use std::path::Path;

use bevy_egui::egui::{self, Color32, RichText, Stroke};
use hungerstrike_core::ReplaceOrReconcile;

use super::{
    category_label, hairline_divider, icon_text_button, icons, inset_strip, kv_row, kv_row_styled,
    money, mono_num, page_heading, pill_badge, primary_cta, secondary_button, section_heading,
    semibold_text, status_banner, studio_card, theme_segmented_picker,
};
use crate::{ocr, platform, theme, AppAction, AppState};

fn humanize_audit_action(action: &str) -> &str {
    match action {
        "confirmed_review" => "Confirmed receipt",
        "corrected_review" => "Corrected receipt",
        "separate_purchase_confirmed" => "Separate purchase confirmed",
        other => other,
    }
}

fn humanize_audit_field(field: &str) -> String {
    match field {
        "reviewed_receipt" => "Initial reviewed receipt".into(),
        "purchase_date" => "Purchase date".into(),
        "source_fingerprint" => "Source receipt".into(),
        "item_count" => "Line count".into(),
        "refund_count" => "Refund count".into(),
        "printed_subtotal_cents" => "Printed subtotal".into(),
        "printed_tax_cents" => "Printed tax".into(),
        "printed_total_cents" => "Printed total".into(),
        "unallocated_cents" => "Reconciliation amount".into(),
        "accepted_unknowns" => "Accepted unknown prices".into(),
        other => other.replace('_', " "),
    }
}

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::default()
                .fill(theme::bg())
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("data_main_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    if !state.message.is_empty() {
                        status_banner(ui, &state.message);
                        ui.add_space(10.0);
                    }
                    draw_data_studio(ctx, ui, state);
                });
        });
}

fn draw_data_studio(ctx: &egui::Context, ui: &mut egui::Ui, state: &mut AppState) {
    page_heading(ui, "Local data & studio settings");
    ui.label(
        RichText::new(
            "Manage workspace appearance, accessibility preferences, portable JSON backups, and immutable audit history.",
        )
        .size(theme::TYPE_BODY)
        .color(theme::muted()),
    );
    ui.add_space(10.0);

    ui.columns(2, |cols| {
        studio_card(&mut cols[0], |ui| {
            section_heading(ui, "Appearance & accessibility");
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Warm Dark Studio is the default. Light provides a daylight linen palette, and System follows your OS preference.",
                )
                .size(theme::TYPE_META)
                .color(theme::muted()),
            );
            ui.add_space(6.0);
            theme_segmented_picker(ui, state, false);

            hairline_divider(ui);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Interface scale")
                        .size(theme::TYPE_BODY)
                        .color(theme::text()),
                );
                ui.spacing_mut().item_spacing.x = 4.0;
                for (label, scale) in [
                    ("90%", 0.90_f32),
                    ("100%", 1.00_f32),
                    ("110%", 1.10_f32),
                    ("125%", 1.25_f32),
                ] {
                    let selected = (state.ui_scale - scale).abs() < 0.02;
                    let btn = egui::Button::new(semibold_text(
                        label,
                        theme::TYPE_META,
                        if selected {
                            Color32::WHITE
                        } else {
                            theme::text()
                        },
                    ))
                    .fill(if selected {
                        theme::accent_fill()
                    } else {
                        theme::surface_2()
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if selected {
                            theme::accent()
                        } else {
                            theme::border()
                        },
                    ))
                    .corner_radius(6)
                    .min_size(egui::vec2(48.0, 26.0));
                    if ui.add(btn).clicked() && !selected {
                        if let Err(err) = state.dispatch(AppAction::SetUiScale(scale)) {
                            state.message = err;
                        }
                    }
                }
            });

            ui.add_space(4.0);
            let mut reduced = state.reduce_motion;
            if ui
                .checkbox(
                    &mut reduced,
                    "Reduce 3D motion (snap kitchen camera and appliance doors)",
                )
                .changed()
            {
                if let Err(err) = state.dispatch(AppAction::SetReduceMotion(reduced)) {
                    state.message = err;
                }
            }

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if icon_text_button(ui, true, icons::Icon::Keyboard, "Keyboard shortcuts")
                    .on_hover_text("Open Keyboard Shortcuts & Controls [F1 / ?]")
                    .clicked()
                {
                    state.show_shortcuts = true;
                }
                ui.label(
                    RichText::new("Press T outside text fields to toggle Dark/Light.")
                        .size(theme::TYPE_MICRO)
                        .color(theme::muted()),
                );
            });
        });

        studio_card(&mut cols[1], |ui| {
            section_heading(ui, "Offline SQLite profile");
            ui.add_space(6.0);
            if !state.data_file_label.is_empty() {
                // Single-line truncated monospace well (fixes broken wide-kerned path wrapping).
                egui::Frame::default()
                    .fill(theme::field())
                    .stroke(Stroke::new(1.0_f32, theme::border_subtle()))
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(mono_num(
                                &state.data_file_label,
                                theme::TYPE_META,
                                theme::accent_bright(),
                            ))
                            .wrap_mode(egui::TextWrapMode::Truncate),
                        )
                        .on_hover_text(&state.data_file_label);
                    });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if icon_text_button(ui, true, icons::Icon::Copy, "Copy path").clicked() {
                        ctx.copy_text(state.data_file_label.clone());
                        state.message = "SQLite profile path copied to clipboard.".into();
                    }
                    if icon_text_button(ui, true, icons::Icon::Folder, "Open folder").clicked() {
                        if let Err(err) = platform::open_folder(Path::new(&state.data_file_label)) {
                            state.message = err;
                        }
                    }
                });
            }
            hairline_divider(ui);
            kv_row(
                ui,
                "Confirmed receipts",
                state.snapshot.receipt_count.to_string(),
            );
            kv_row(
                ui,
                "Active stock lots",
                state
                    .snapshot
                    .lots
                    .iter()
                    .filter(|l| l.quantity != "0")
                    .count()
                    .to_string(),
            );
            kv_row_styled(ui, "OCR engine", ocr::ENGINE_LABEL.to_string(), false);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                pill_badge(ui, "NO CLOUD", theme::success(), theme::success_fill());
                pill_badge(ui, "NO TELEMETRY", theme::success(), theme::success_fill());
                pill_badge(
                    ui,
                    "NON-DESTRUCTIVE RECOVERY",
                    theme::info(),
                    theme::info_fill(),
                );
            });
        });
    });

    ui.add_space(12.0);
    studio_card(ui, |ui| {
        section_heading(ui, "Portable JSON backup & restore");
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Backups are self-contained local JSON files (raw receipt photos and OCR text are never stored). Always preview an incoming backup before reconciling or replacing.",
            )
            .size(theme::TYPE_META)
            .color(theme::muted()),
        );
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            if primary_cta(ui, true, "Export JSON backup…").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON backup", &["json"])
                    .save_file()
                {
                    let result = state.export_backup_bytes().and_then(|bytes| {
                        let parent = path.parent().ok_or("backup path has no parent")?;
                        let mut temp =
                            tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
                        temp.write_all(&bytes).map_err(|e| e.to_string())?;
                        temp.persist(&path).map_err(|e| e.to_string())?;
                        Ok(())
                    });
                    state.message = result
                        .map(|_| format!("Saved backup to {}", path.display()))
                        .unwrap_or_else(|e| e);
                }
            }

            if secondary_button(ui, true, "Open backup for preview…").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON backup", &["json"])
                    .pick_file()
                {
                    let result = std::fs::read(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| state.dispatch(AppAction::PreviewBackup(bytes)));
                    match result {
                        Ok(()) => state.message = format!("Preview loaded from {}", path.display()),
                        Err(error) => state.message = error,
                    }
                }
            }

            // Strictly gated on state.has_restore_point so users never click a guaranteed error.
            if secondary_button(ui, state.has_restore_point, "Undo last replacement")
                .on_hover_text(if state.has_restore_point {
                    "Restore the automatic local snapshot captured before the last Replace import"
                } else {
                    "Available immediately after a Replace import (before newer edits)"
                })
                .clicked()
            {
                if let Err(error) = state.dispatch(AppAction::UndoBackup) {
                    state.message = error;
                }
            }
        });

        if let Some(preview) = state.backup_preview.clone() {
            hairline_divider(ui);
            let mut mode = None;
            let mut clear_preview = false;
            inset_strip(ui, theme::panel(), |ui| {
                ui.label(semibold_text(
                    "Incoming backup preview",
                    theme::TYPE_BODY,
                    theme::text(),
                ));
                ui.add_space(4.0);
                ui.columns(2, |cols| {
                    kv_row(
                        &mut cols[0],
                        "Incoming receipts",
                        preview.incoming_receipts.to_string(),
                    );
                    kv_row(
                        &mut cols[0],
                        "Incoming stock lots",
                        preview.incoming_lots.to_string(),
                    );
                    kv_row(
                        &mut cols[1],
                        "Existing receipts",
                        preview.existing_receipts.to_string(),
                    );
                    kv_row(
                        &mut cols[1],
                        "Duplicates / ID conflicts",
                        format!(
                            "{} / {}",
                            preview.duplicate_receipts, preview.conflicting_identifiers
                        ),
                    );
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_cta(ui, true, "Reconcile non-overlapping data").clicked() {
                        mode = Some(ReplaceOrReconcile::Reconcile);
                    }
                    if secondary_button(ui, true, "Replace current data (saves restore point)")
                        .clicked()
                    {
                        mode = Some(ReplaceOrReconcile::Replace);
                    }
                    if secondary_button(ui, true, "Close preview").clicked() {
                        clear_preview = true;
                    }
                });
            });
            if clear_preview {
                state.backup_bytes = None;
                state.backup_preview = None;
            }
            if let Some(mode) = mode {
                if let Err(error) = state.dispatch(AppAction::ApplyBackup(mode)) {
                    state.message = error;
                }
            }
        }
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        studio_card(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Receipt revision history");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &format!("{} EVENTS", state.snapshot.receipt_edits.len()),
                        theme::muted(),
                        theme::panel(),
                    );
                });
            });
            ui.add_space(4.0);
            if state.snapshot.receipt_edits.is_empty() {
                ui.label(
                    RichText::new("No receipt confirmations or corrections recorded yet.")
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
            } else {
                for (idx, edit) in state.snapshot.receipt_edits.iter().enumerate() {
                    if idx > 0 {
                        hairline_divider(ui);
                    }
                    inset_strip(ui, theme::panel(), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(mono_num(
                                format!("#{} {}", edit.sequence, edit.receipt_id),
                                theme::TYPE_META,
                                theme::accent_bright(),
                            ));
                            ui.label(semibold_text(
                                humanize_audit_action(&edit.action),
                                theme::TYPE_BODY,
                                theme::text(),
                            ));
                        });
                        let fields = edit
                            .fields_changed
                            .iter()
                            .map(|f| humanize_audit_field(f))
                            .collect::<Vec<_>>()
                            .join(", ");
                        ui.label(
                            RichText::new(format!(
                                "Total: {} to {} · {}",
                                edit.before_total_cents
                                    .map(money)
                                    .unwrap_or_else(|| "new".into()),
                                edit.after_total_cents
                                    .map(money)
                                    .unwrap_or_else(|| "unknown".into()),
                                fields
                            ))
                            .size(theme::TYPE_META)
                            .color(theme::muted()),
                        );
                    });
                }
            }
        });

        studio_card(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Category edit history");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &format!("{} EDITS", state.snapshot.category_edits.len()),
                        theme::muted(),
                        theme::panel(),
                    );
                });
            });
            ui.add_space(4.0);
            if state.snapshot.category_edits.is_empty() {
                ui.label(
                    RichText::new("No post-confirmation category changes recorded yet.")
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
            } else {
                for (idx, edit) in state.snapshot.category_edits.iter().enumerate() {
                    if idx > 0 {
                        hairline_divider(ui);
                    }
                    inset_strip(ui, theme::panel(), |ui| {
                        ui.label(mono_num(
                            format!("#{} {} / {}", edit.sequence, edit.receipt_id, edit.line_id),
                            theme::TYPE_META,
                            theme::text(),
                        ));
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(category_label(&edit.from))
                                    .size(theme::TYPE_META)
                                    .color(theme::muted()),
                            );
                            icons::inline(ui, icons::Icon::ArrowRight, 12.0, theme::accent());
                            ui.label(semibold_text(
                                category_label(&edit.to),
                                theme::TYPE_META,
                                theme::accent_bright(),
                            ));
                        });
                    });
                }
            }
        });
    });
}
