use std::io::Write;

use bevy_egui::egui::{self, RichText};
use hungerstrike_core::ReplaceOrReconcile;

use super::{
    kv_row, money, pill_badge, primary_cta, secondary_button, section_eyebrow, status_banner,
    studio_card, subtle_card, theme_segmented_picker,
};
use crate::{ocr, theme, AppAction, AppState};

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
                    draw_data_studio(ui, state);
                });
        });
}

fn draw_data_studio(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "DATA STUDIO  /  APPEARANCE, BACKUPS & AUDIT TRAIL");
    ui.heading("Local data & studio settings");
    ui.label(
        RichText::new(
            "Manage workspace appearance, export or reconcile portable JSON backups, and inspect immutable audit events.",
        )
        .size(13.0)
        .color(theme::muted()),
    );
    ui.add_space(8.0);

    ui.columns(2, |cols| {
        studio_card(&mut cols[0], |ui| {
            section_eyebrow(ui, "WORKSPACE APPEARANCE");
            ui.label(RichText::new("Display theme").size(17.5).strong());
            ui.label(
                RichText::new(
                    "PWDS Strike Dark Studio is the default look. Light provides a high-contrast daylight palette, and System tracks your OS setting.",
                )
                .size(12.5)
                .color(theme::muted()),
            );
            ui.add_space(6.0);
            theme_segmented_picker(ui, state, false);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, true, "Keyboard shortcuts [?]").clicked() {
                    state.show_shortcuts = true;
                }
                ui.label(
                    RichText::new("Press T anytime outside text fields to toggle Dark/Light.")
                        .size(11.5)
                        .color(theme::muted()),
                );
            });
        });

        studio_card(&mut cols[1], |ui| {
            section_eyebrow(ui, "STORAGE & PRIVACY");
            ui.label(RichText::new("Offline SQLite profile").size(17.5).strong());
            if !state.data_file_label.is_empty() {
                ui.label(
                    RichText::new(&state.data_file_label)
                        .monospace()
                        .size(11.5)
                        .color(theme::accent_bright()),
                );
            }
            ui.add_space(4.0);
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
            kv_row(ui, "OCR engine", ocr::ENGINE_LABEL.to_string());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                pill_badge(ui, "NO CLOUD", theme::success(), theme::success_fill());
                pill_badge(ui, "NO TELEMETRY", theme::success(), theme::success_fill());
                pill_badge(ui, "NON-DESTRUCTIVE DB RECOVERY", theme::info(), theme::info_fill());
            });
        });
    });

    ui.add_space(12.0);
    studio_card(ui, |ui| {
        section_eyebrow(ui, "PORTABLE JSON BACKUP & RESTORE");
        ui.label(
            RichText::new("Backup, preview & reconcile")
                .size(17.5)
                .strong(),
        );
        ui.label(
            RichText::new(
                "Backups are self-contained local JSON files (raw receipt photos and OCR text are never stored). Always preview an incoming backup before reconciling or replacing.",
            )
            .size(12.5)
            .color(theme::muted()),
        );
        ui.add_space(6.0);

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

            if secondary_button(ui, true, "Undo last replacement")
                .on_hover_text(
                    "Restores the automatic local snapshot captured before the last Replace import",
                )
                .clicked()
            {
                if let Err(error) = state.dispatch(AppAction::UndoBackup) {
                    state.message = error;
                }
            }
        });

        if let Some(preview) = state.backup_preview.clone() {
            ui.add_space(8.0);
            let mut mode = None;
            let mut clear_preview = false;
            subtle_card(ui, |ui| {
                section_eyebrow(ui, "INCOMING BACKUP PREVIEW");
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
                ui.add_space(6.0);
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
                section_eyebrow(ui, "AUDIT TRAIL");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &format!("{} EVENTS", state.snapshot.receipt_edits.len()),
                        theme::muted(),
                        theme::panel(),
                    );
                });
            });
            ui.label(
                RichText::new("Receipt revision history")
                    .size(16.5)
                    .strong(),
            );
            if state.snapshot.receipt_edits.is_empty() {
                ui.label(
                    RichText::new(
                        "No receipt corrections or separate-purchase events recorded yet.",
                    )
                    .size(12.5)
                    .color(theme::muted()),
                );
            } else {
                for edit in &state.snapshot.receipt_edits {
                    subtle_card(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "#{}  {} · {}",
                                edit.sequence, edit.receipt_id, edit.action
                            ))
                            .strong(),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Total: {} → {}  ·  Fields: {}",
                                edit.before_total_cents
                                    .map(money)
                                    .unwrap_or_else(|| "new".into()),
                                edit.after_total_cents
                                    .map(money)
                                    .unwrap_or_else(|| "unknown".into()),
                                edit.fields_changed.join(", ")
                            ))
                            .size(11.5)
                            .color(theme::muted()),
                        );
                    });
                    ui.add_space(4.0);
                }
            }
        });

        studio_card(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                section_eyebrow(ui, "AUDIT TRAIL");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &format!("{} EDITS", state.snapshot.category_edits.len()),
                        theme::muted(),
                        theme::panel(),
                    );
                });
            });
            ui.label(RichText::new("Category edit history").size(16.5).strong());
            if state.snapshot.category_edits.is_empty() {
                ui.label(
                    RichText::new("No post-confirmation category changes recorded yet.")
                        .size(12.5)
                        .color(theme::muted()),
                );
            } else {
                for edit in &state.snapshot.category_edits {
                    subtle_card(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "#{}  {} / {}",
                                edit.sequence, edit.receipt_id, edit.line_id
                            ))
                            .strong(),
                        );
                        ui.label(
                            RichText::new(format!("{}  →  {}", edit.from, edit.to))
                                .size(12.0)
                                .color(theme::accent_bright()),
                        );
                    });
                    ui.add_space(4.0);
                }
            }
        });
    });
}
