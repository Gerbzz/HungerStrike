use bevy_egui::egui::{self, RichText};
use hungerstrike_core::{review, DraftItem, ReceiptDraft, RefundLine};

use super::{
    kv_row, money, parse_money, pill_badge, primary_cta, secondary_button, section_eyebrow,
    status_banner, studio_card, subtle_card,
};
use crate::{ocr, theme, AppAction, AppState, ReceiptCommit};

const CATEGORIES: &[(&str, &str)] = &[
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

fn category_label(category: &str) -> String {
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

fn category_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, category: &mut String) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(category_label(category))
        .width(185.0)
        .show_ui(ui, |ui| {
            for (value, label) in CATEGORIES {
                ui.selectable_value(category, (*value).to_string(), *label);
            }
        });
}

fn money_field(ui: &mut egui::Ui, value: &mut i64) -> egui::Response {
    ui.add(
        egui::DragValue::new(value)
            .speed(1)
            .range(-100_000_000..=100_000_000)
            .custom_formatter(|n, _| money(n as i64))
            .custom_parser(|text| parse_money(text).map(|cents| cents as f64)),
    )
}

fn optional_money(ui: &mut egui::Ui, label: &str, value: &mut Option<i64>) {
    ui.horizontal(|ui| {
        ui.add_sized([122.0, 22.0], egui::Label::new(label));
        let mut known = value.is_some();
        if ui
            .checkbox(&mut known, "printed")
            .on_hover_text("Untick when the receipt does not print this total")
            .changed()
        {
            *value = if known { Some(0) } else { None };
        }
        if let Some(amount) = value.as_mut() {
            money_field(ui, amount);
        } else {
            pill_badge(ui, "UNKNOWN", theme::warn(), theme::warn_fill());
        }
    });
}

fn text_field(ui: &mut egui::Ui, value: &mut Option<String>, width: f32, hint: &str) -> bool {
    let mut text = value.clone().unwrap_or_default();
    let changed = ui
        .add(
            egui::TextEdit::singleline(&mut text)
                .desired_width(width)
                .hint_text(hint),
        )
        .changed();
    if changed {
        *value = if text.trim().is_empty() {
            None
        } else {
            Some(text.trim().to_string())
        };
    }
    changed
}

fn ensure_preview_texture(ctx: &egui::Context, state: &mut AppState) {
    if state.receipt_texture.is_some() {
        return;
    }
    let Some(preview) = &state.receipt_preview else {
        return;
    };
    let size = [preview.width as usize, preview.height as usize];
    if preview.rgba.len() != size[0] * size[1] * 4 {
        return;
    }
    state.receipt_texture = Some(ctx.load_texture(
        "active_receipt_scan_preview",
        egui::ColorImage::from_rgba_unmultiplied(size, &preview.rgba),
        egui::TextureOptions::LINEAR,
    ));
}

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    ensure_preview_texture(ctx, state);
    let win_w = ctx.content_rect().width();
    let summary_default_w = if win_w < 1180.0 {
        (win_w * 0.24).clamp(240.0, 316.0)
    } else {
        316.0
    };
    let photo_default_w = if win_w < 1180.0 {
        (win_w * 0.26).clamp(230.0, 370.0)
    } else {
        370.0
    };

    // Resizable right reconciliation & confirmation inspector.
    egui::SidePanel::right("receipt_review_summary")
        .resizable(true)
        .default_width(summary_default_w)
        .width_range(236.0..=440.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("receipt_inspector_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| draw_reconciliation_inspector(ui, state));
        });

    // Resizable side-by-side Receipt Photo Viewer when an OCR photo scan is active!
    if state.receipt_preview.is_some() && state.show_receipt_photo {
        egui::SidePanel::left("receipt_photo_split")
            .resizable(true)
            .default_width(photo_default_w)
            .width_range(220.0..=620.0)
            .frame(
                egui::Frame::default()
                    .fill(theme::panel())
                    .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                draw_photo_split_panel(ui, state);
            });
    }

    egui::CentralPanel::default()
        .frame(
            egui::Frame::default()
                .fill(theme::bg())
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("receipt_editor_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    if !state.message.is_empty() {
                        status_banner(ui, &state.message);
                        ui.add_space(10.0);
                    }
                    draw_receipt_editor(ui, state);
                });
        });
}

fn draw_photo_split_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        section_eyebrow(ui, "SCANNED RECEIPT PHOTO");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if secondary_button(ui, true, "Hide").clicked() {
                state.show_receipt_photo = false;
            }
        });
    });

    let Some(preview) = state.receipt_preview.clone() else {
        return;
    };

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if secondary_button(ui, state.receipt_zoom > 0.55, "−").clicked() {
            state.receipt_zoom = (state.receipt_zoom - 0.25).max(0.5);
        }
        pill_badge(
            ui,
            &format!("{:.0}%", state.receipt_zoom * 100.0),
            theme::text(),
            theme::surface(),
        );
        if secondary_button(ui, state.receipt_zoom < 2.45, "+").clicked() {
            state.receipt_zoom = (state.receipt_zoom + 0.25).min(2.5);
        }
        if secondary_button(ui, (state.receipt_zoom - 1.0).abs() > 0.01, "Fit").clicked() {
            state.receipt_zoom = 1.0;
        }
        ui.checkbox(&mut state.show_ocr_boxes, "OCR boxes");
    });

    ui.label(
        RichText::new(format!(
            "{}×{} px · {} detected text boxes · held in RAM only",
            preview.width,
            preview.height,
            preview.boxes.len()
        ))
        .size(11.5)
        .color(theme::muted()),
    );
    ui.add_space(4.0);

    egui::Frame::default()
        .fill(theme::field())
        .stroke(egui::Stroke::new(1.0_f32, theme::border()))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            let avail_w = (ui.available_width() - 4.0).max(160.0);
            let aspect = preview.height.max(1) as f32 / preview.width.max(1) as f32;
            let draw_w = avail_w * state.receipt_zoom;
            let draw_h = draw_w * aspect;

            egui::ScrollArea::both()
                .id_salt("receipt_photo_canvas_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some(tex) = &state.receipt_texture {
                        let resp = ui.add(egui::Image::new((tex.id(), egui::vec2(draw_w, draw_h))));
                        if state.show_ocr_boxes {
                            let img_rect = resp.rect;
                            let stroke = egui::Stroke::new(1.25_f32, theme::accent());
                            for (idx, ocr_box) in preview.boxes.iter().enumerate() {
                                let [l, t, r, b] = ocr_box.norm_rect;
                                let box_rect = egui::Rect::from_min_max(
                                    egui::pos2(
                                        img_rect.left() + l * img_rect.width(),
                                        img_rect.top() + t * img_rect.height(),
                                    ),
                                    egui::pos2(
                                        img_rect.left() + r * img_rect.width(),
                                        img_rect.top() + b * img_rect.height(),
                                    ),
                                );
                                ui.painter().rect(
                                    box_rect,
                                    2,
                                    egui::Color32::from_rgba_unmultiplied(249, 115, 22, 22),
                                    stroke,
                                    egui::StrokeKind::Outside,
                                );
                                ui.interact(
                                    box_rect,
                                    ui.id().with(("ocr_box_hover", idx)),
                                    egui::Sense::hover(),
                                )
                                .on_hover_text(format!("OCR read: {}", ocr_box.text));
                            }
                        }
                    }
                });
        });
}

fn draw_reconciliation_inspector(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "RECEIPT  /  VERIFICATION");
    ui.heading("Reconciliation");
    ui.add_space(4.0);

    if let Some(draft) = &state.draft {
        let valid = review(draft.clone()).is_ok();
        let total_lines = draft.items.len();
        let checked = draft.items.iter().filter(|item| item.reviewed).count();
        let ready = valid && checked == total_lines;

        studio_card(ui, |ui| {
            let (badge_text, fg, bg) = if ready {
                ("READY TO CONFIRM", theme::success(), theme::success_fill())
            } else if valid {
                ("AWAITING LINE CHECKS", theme::warn(), theme::warn_fill())
            } else {
                ("NEEDS CORRECTION", theme::warn(), theme::warn_fill())
            };
            pill_badge(ui, badge_text, fg, bg);
            ui.add_space(6.0);

            let progress = if total_lines == 0 {
                0.0
            } else {
                checked as f32 / total_lines as f32
            };
            ui.add(
                egui::ProgressBar::new(progress)
                    .desired_width(ui.available_width())
                    .fill(if checked == total_lines && total_lines > 0 {
                        theme::success()
                    } else {
                        theme::accent()
                    })
                    .text(format!("{checked} / {total_lines} lines verified")),
            );
            ui.add_space(6.0);

            let summed_items: Option<i64> = draft
                .items
                .iter()
                .try_fold(0_i64, |sum, item| sum.checked_add(item.net_cents?));
            let refunds_sum: i64 = draft.refunds.iter().map(|r| r.amount_cents).sum();
            kv_row(
                ui,
                "Summed items",
                summed_items
                    .map(money)
                    .unwrap_or_else(|| "has unknown".into()),
            );
            if refunds_sum != 0 {
                kv_row(ui, "Refund lines", money(refunds_sum));
            }
            if let Some(adj) = draft.unallocated_cents {
                kv_row(ui, "Reconciliation", money(adj));
            }
            ui.separator();
            kv_row(
                ui,
                "Printed subtotal",
                draft
                    .printed_subtotal_cents
                    .map(money)
                    .unwrap_or_else(|| "unknown".into()),
            );
            kv_row(
                ui,
                "Printed tax",
                draft
                    .printed_tax_cents
                    .map(money)
                    .unwrap_or_else(|| "unknown".into()),
            );
            kv_row(
                ui,
                "Printed total",
                draft
                    .printed_total_cents
                    .map(money)
                    .unwrap_or_else(|| "unknown".into()),
            );
            kv_row(ui, "Scanner flags", draft.uncertainty.len().to_string());
        });

        if state.source_match.is_some() {
            ui.add_space(8.0);
            subtle_card(ui, |ui| {
                pill_badge(
                    ui,
                    "DUPLICATE SOURCE DETECTED",
                    theme::warn(),
                    theme::warn_fill(),
                );
                ui.label(
                    RichText::new(
                        "Matches an already confirmed receipt source. Re-confirming is idempotent unless acknowledged as a separate purchase.",
                    )
                    .size(12.0)
                    .color(theme::muted()),
                );
            });
        }
    } else {
        subtle_card(ui, |ui| {
            ui.label(RichText::new("No active receipt draft").strong());
            ui.label(
                RichText::new(
                    "Open a local PNG/JPEG receipt photo for offline OCR or paste raw receipt lines, then verify each line.",
                )
                .size(12.5)
                .color(theme::muted()),
            );
        });
    }

    ui.add_space(12.0);
    studio_card(ui, |ui| {
        section_eyebrow(ui, "SAFEGUARD RULES");
        for rule in [
            "Every purchase line must be ticked after human comparison.",
            "Subtotal + tax must reconcile with printed total.",
            "Receipts never invent expiry dates; opt-in estimates are labelled.",
            "Photo pixels and raw OCR text are wiped on confirm or discard.",
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("•").color(theme::accent()));
                ui.label(RichText::new(rule).size(12.0).color(theme::muted()));
            });
        }
    });
}

fn run_estimate(state: &mut AppState, draft: &mut ReceiptDraft, index: Option<usize>) {
    state.draft = Some(draft.clone());
    let result = state.dispatch(AppAction::EstimateExpiry(index));
    if let Some(updated) = state.draft.take() {
        *draft = updated;
    }
    if let Err(error) = result {
        state.message = error;
    }
}

fn draw_receipt_editor(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "RECEIPT STUDIO  /  OFFLINE OCR & LINE REVIEW");
    ui.horizontal(|ui| {
        ui.heading("Add & verify a receipt");
        if state.receipt_preview.is_some() && !state.show_receipt_photo {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_button(ui, true, "Show receipt photo").clicked() {
                    state.show_receipt_photo = true;
                }
            });
        }
    });
    ui.label(
        RichText::new(
            "Scan a PNG/JPEG receipt offline or paste text. Nothing touches SQLite until every line is checked and totals reconcile.",
        )
        .size(13.0)
        .color(theme::muted()),
    );
    ui.add_space(8.0);

    let running = state.ocr_running();
    studio_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if primary_cta(ui, !running, "Scan receipt photo…")
                .on_hover_text(format!(
                    "PNG or JPEG up to 8 MB, read locally with {}.",
                    ocr::ENGINE_LABEL
                ))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Choose a receipt photo")
                    .add_filter("Receipt photo", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    let result = std::fs::metadata(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|metadata| {
                            if metadata.len() > ocr::MAX_IMAGE_BYTES as u64 {
                                Err("That photo is over the 8 MB limit".into())
                            } else {
                                std::fs::read(&path).map_err(|e| e.to_string())
                            }
                        })
                        .and_then(|bytes| state.dispatch(AppAction::StartOcr(bytes)));
                    if let Err(error) = result {
                        state.message = format!("{error}. You can paste the text instead.");
                    }
                }
            }
            if secondary_button(
                ui,
                !running && !state.raw_text.trim().is_empty(),
                "Parse pasted text",
            )
            .clicked()
            {
                if let Err(error) = state.dispatch(AppAction::ParseReceipt) {
                    state.message = error;
                }
            }
            if secondary_button(
                ui,
                running || state.draft.is_some() || !state.raw_text.is_empty(),
                if running {
                    "Cancel scan"
                } else {
                    "Discard draft"
                },
            )
            .on_hover_text("Stops any active OCR job and wipes temporary draft & photo RAM")
            .clicked()
            {
                let _ = state.dispatch(AppAction::CancelReceipt);
            }
            if running {
                ui.add(egui::Spinner::new().color(theme::accent()));
                ui.label(
                    RichText::new("Running offline ocrs detection & recognition…")
                        .size(13.0)
                        .color(theme::accent_bright()),
                );
            }
        });

        ui.add_space(4.0);
        egui::CollapsingHeader::new("Raw / pasted receipt text")
            .id_salt("receipt_source_text")
            .default_open(state.draft.is_none())
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("receipt_source_scroll")
                    .max_height(160.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut state.raw_text)
                                .desired_width(ui.available_width())
                                .desired_rows(6)
                                .font(egui::TextStyle::Monospace)
                                .hint_text(
                                    "DATE 2026-10-12\nMILK 2% 1 GAL 4.29\nSUBTOTAL 4.29\nTAX 0.00\nTOTAL 4.29",
                                ),
                        );
                    });
            });
    });

    let Some(mut draft) = state.draft.take() else {
        ui.add_space(12.0);
        subtle_card(ui, |ui| {
            ui.horizontal(|ui| {
                pill_badge(
                    ui,
                    "PRIVACY GUARANTEE",
                    theme::success(),
                    theme::success_fill(),
                );
                ui.label(
                    RichText::new(
                        "Receipt photos and raw OCR text never leave memory; only verified item fields and sanitized audit hashes are stored.",
                    )
                    .size(12.5)
                    .color(theme::muted()),
                );
            });
        });
        return;
    };

    ui.add_space(10.0);
    studio_card(ui, |ui| {
        section_eyebrow(ui, "RECEIPT HEADER");
        egui::Grid::new("receipt_detail_grid")
            .num_columns(2)
            .spacing(egui::vec2(16.0, 8.0))
            .show(ui, |ui| {
                ui.label("Receipt ID");
                let previous_id = draft.id.clone();
                if ui
                    .add(egui::TextEdit::singleline(&mut draft.id).desired_width(190.0))
                    .changed()
                {
                    for item in &mut draft.items {
                        if let Some(suffix) = item.line_id.strip_prefix(&format!("{previous_id}-L"))
                        {
                            item.line_id = format!("{}-L{}", draft.id, suffix);
                        }
                    }
                    state.separate_ack = false;
                }
                ui.end_row();

                ui.label("Purchase date");
                let previous_date = draft.purchase_date.clone();
                ui.horizontal(|ui| {
                    text_field(ui, &mut draft.purchase_date, 124.0, "YYYY-MM-DD");
                    ui.label(
                        RichText::new("Used for spending periods; never sets an expiry date.")
                            .size(12.0)
                            .color(theme::muted()),
                    );
                });
                if draft.purchase_date != previous_date {
                    state.separate_ack = false;
                }
                ui.end_row();
            });

        ui.add_space(4.0);
        optional_money(ui, "Printed subtotal", &mut draft.printed_subtotal_cents);
        optional_money(ui, "Printed tax", &mut draft.printed_tax_cents);
        optional_money(ui, "Printed total", &mut draft.printed_total_cents);

        if let Some((id, date)) = &state.source_match {
            ui.add_space(6.0);
            egui::Frame::default()
                .fill(theme::warn_fill())
                .stroke(egui::Stroke::new(1.0_f32, theme::warn()))
                .corner_radius(7)
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Matches saved receipt {id} ({date}). Confirming again records a no-op duplicate."
                        ))
                        .size(12.5)
                        .color(theme::warn()),
                    );
                    ui.checkbox(
                        &mut state.separate_ack,
                        "This is a genuinely separate purchase (I assigned a unique receipt ID & date)",
                    );
                });
        }
    });

    ui.add_space(12.0);
    let total_lines = draft.items.len();
    let checked = draft.items.iter().filter(|item| item.reviewed).count();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Purchase lines").strong().size(17.0));
        pill_badge(
            ui,
            &format!("{checked} / {total_lines} VERIFIED"),
            if checked == total_lines && total_lines > 0 {
                theme::success()
            } else {
                theme::warn()
            },
            if checked == total_lines && total_lines > 0 {
                theme::success_fill()
            } else {
                theme::warn_fill()
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Compare each line against the receipt, edit fields, then tick")
                    .size(12.0)
                    .color(theme::muted()),
            );
        });
    });

    let mut remove = None;
    let mut estimate = None;
    for (index, item) in draft.items.iter_mut().enumerate() {
        draw_draft_line(ui, index, item, &mut remove, &mut estimate);
        ui.add_space(6.0);
    }
    if let Some(index) = remove {
        draft.items.remove(index);
    }

    let mut estimate_all = false;
    ui.horizontal_wrapped(|ui| {
        if secondary_button(ui, true, "+ Add item line").clicked() {
            let mut index = 1;
            while draft
                .items
                .iter()
                .any(|item| item.line_id == format!("{}-L{index:02}", draft.id))
            {
                index += 1;
            }
            draft.items.push(DraftItem {
                line_id: format!("{}-L{index:02}", draft.id),
                raw: String::new(),
                name: String::new(),
                quantity: Some("1".into()),
                unit: Some("each".into()),
                gross_cents: Some(0),
                discount_cents: 0,
                net_cents: Some(0),
                category: "food.pantry".into(),
                expiry_date: None,
                expiry_estimated: false,
                uncertainty: vec!["added during review".into()],
                reviewed: false,
            });
        }
        if secondary_button(ui, true, "Estimate expiry for undated food")
            .on_hover_text("Fills clearly labelled estimates only on food lines with no date")
            .clicked()
        {
            estimate_all = true;
        }
    });
    if estimate_all {
        run_estimate(state, &mut draft, None);
    } else if let Some(index) = estimate {
        run_estimate(state, &mut draft, Some(index));
    }

    ui.add_space(8.0);
    egui::CollapsingHeader::new(format!(
        "Refunds and unallocated adjustments ({})",
        draft.refunds.len() + draft.unallocated_adjustments.len()
    ))
    .id_salt("refunds_and_adjustments")
    .default_open(!draft.refunds.is_empty() || !draft.unallocated_adjustments.is_empty())
    .show(ui, |ui| {
        let mut remove_refund = None;
        for (index, refund) in draft.refunds.iter_mut().enumerate() {
            studio_card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(
                        ui,
                        &format!("REFUND #{}", index + 1),
                        theme::info(),
                        theme::info_fill(),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut refund.name)
                            .desired_width(180.0)
                            .hint_text("Item name"),
                    );
                    category_picker(ui, ("refund_category", index), &mut refund.category);
                    ui.label("Amount");
                    money_field(ui, &mut refund.amount_cents);
                    if secondary_button(ui, true, "Remove").clicked() {
                        remove_refund = Some(index);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Qty");
                    text_field(ui, &mut refund.quantity, 56.0, "1");
                    ui.label("Unit");
                    text_field(ui, &mut refund.unit, 64.0, "each");
                    ui.label("Original line ID");
                    text_field(ui, &mut refund.original_line_id, 120.0, "optional");
                    ui.label("Reverse stock qty");
                    text_field(ui, &mut refund.inventory_quantity_to_reverse, 56.0, "0");
                });
            });
            ui.add_space(4.0);
        }
        if let Some(index) = remove_refund {
            draft.refunds.remove(index);
        }
        if secondary_button(ui, true, "+ Add refund line").clicked() {
            draft.refunds.push(RefundLine {
                name: String::new(),
                category: "food.pantry".into(),
                quantity: Some("1".into()),
                unit: Some("each".into()),
                amount_cents: -1,
                original_line_id: None,
                inventory_quantity_to_reverse: None,
            });
        }
        ui.separator();
        ui.label(
            RichText::new("Unallocated receipt adjustments:")
                .size(12.5)
                .color(theme::muted()),
        );
        let mut remove_adjustment = None;
        for (index, line) in draft.unallocated_adjustments.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(line);
                if secondary_button(ui, true, "Remove").clicked() {
                    remove_adjustment = Some(index);
                }
            });
        }
        if let Some(index) = remove_adjustment {
            draft.unallocated_adjustments.remove(index);
        }
        if secondary_button(ui, true, "+ Add adjustment note").clicked() {
            draft.unallocated_adjustments.push(String::new());
        }
        optional_money(ui, "Reconciliation", &mut draft.unallocated_cents);
        ui.checkbox(
            &mut draft.accepted_unknowns,
            "Accept unknown item prices, balanced explicitly by reconciliation",
        );
    });

    ui.add_space(12.0);
    let problems = crate::review_hints::receipt_problems(&draft);
    let valid = review(draft.clone()).is_ok();
    let unchecked = draft.items.iter().filter(|item| !item.reviewed).count();
    let ready = valid && unchecked == 0;
    let mut confirmed = false;

    studio_card(ui, |ui| {
        section_eyebrow(ui, "FINAL COMMIT");
        if ready {
            ui.colored_label(
                theme::success(),
                "Totals reconcile and every line is human-verified. Ready to commit to local SQLite.",
            );
        } else {
            for problem in &problems {
                ui.colored_label(theme::warn(), format!("• {problem}"));
            }
            if !valid && problems.is_empty() {
                ui.colored_label(
                    theme::warn(),
                    "• Resolve the line-level warnings highlighted above.",
                );
            }
            if unchecked > 0 {
                ui.colored_label(
                    theme::warn(),
                    format!(
                        "• Tick every purchase line after verifying it ({unchecked} remaining)."
                    ),
                );
            }
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if primary_cta(ui, ready, "Confirm & stock kitchen").clicked() {
                state.draft = Some(draft.clone());
                match state.dispatch(AppAction::Commit(ReceiptCommit::New)) {
                    Ok(()) => confirmed = true,
                    Err(error) => state.message = error,
                }
            }
            if state.source_match.is_some()
                && secondary_button(
                    ui,
                    ready && state.separate_ack,
                    "Confirm as separate purchase",
                )
                .clicked()
            {
                state.draft = Some(draft.clone());
                match state.dispatch(AppAction::Commit(ReceiptCommit::Separate)) {
                    Ok(()) => confirmed = true,
                    Err(error) => state.message = error,
                }
            }
            if secondary_button(ui, ready, "Replace saved receipt with matching ID")
                .on_hover_text("Atomically updates an earlier receipt with the same ID if stock has not been consumed")
                .clicked()
            {
                state.draft = Some(draft.clone());
                match state.dispatch(AppAction::Commit(ReceiptCommit::Correct)) {
                    Ok(()) => confirmed = true,
                    Err(error) => state.message = error,
                }
            }
        });
    });

    if !confirmed {
        state.draft = Some(draft);
    }
}

fn draw_draft_line(
    ui: &mut egui::Ui,
    index: usize,
    item: &mut DraftItem,
    remove: &mut Option<usize>,
    estimate: &mut Option<usize>,
) {
    let problems = crate::review_hints::line_problems(item);
    let border = if !problems.is_empty() {
        theme::warn()
    } else if item.reviewed {
        theme::success()
    } else {
        theme::border()
    };
    let fill = if item.reviewed {
        theme::success_fill()
    } else {
        theme::surface()
    };

    egui::Frame::default()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .corner_radius(9)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.checkbox(&mut item.reviewed, "")
                    .on_hover_text("Tick after comparing this line with the receipt");
                pill_badge(
                    ui,
                    &format!("#{:02}", index + 1),
                    theme::muted(),
                    theme::panel(),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut item.name)
                        .desired_width((ui.available_width() - 200.0).max(130.0))
                        .hint_text("Item name")
                        .font(egui::TextStyle::Button),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, true, "Remove")
                        .on_hover_text("Remove this line from the draft")
                        .clicked()
                    {
                        *remove = Some(index);
                    }
                    if item.reviewed {
                        pill_badge(ui, "VERIFIED", theme::success(), theme::panel());
                    } else {
                        pill_badge(ui, "UNCHECKED", theme::warn(), theme::warn_fill());
                    }
                });
            });

            if !item.raw.trim().is_empty() {
                ui.label(
                    RichText::new(format!("OCR: {}", item.raw.trim()))
                        .monospace()
                        .size(11.5)
                        .color(theme::muted()),
                );
            }

            ui.horizontal_wrapped(|ui| {
                ui.label("Qty");
                text_field(ui, &mut item.quantity, 56.0, "1");
                ui.label("Unit");
                text_field(ui, &mut item.unit, 66.0, "each");
                category_picker(ui, ("draft_category", index), &mut item.category);
                ui.label("Gross");
                let mut gross = item.gross_cents.unwrap_or(0);
                if item.gross_cents.is_some() {
                    if money_field(ui, &mut gross).changed() {
                        item.gross_cents = Some(gross);
                    }
                } else if secondary_button(ui, true, "Enter price").clicked() {
                    item.gross_cents = Some(0);
                }
                ui.label("Disc");
                money_field(ui, &mut item.discount_cents);
                item.net_cents = item
                    .gross_cents
                    .and_then(|g| g.checked_add(item.discount_cents));
                ui.label(
                    RichText::new(format!(
                        "= {}",
                        item.net_cents
                            .map(money)
                            .unwrap_or_else(|| "unknown".into())
                    ))
                    .strong()
                    .color(theme::accent_bright()),
                );
            });

            ui.horizontal_wrapped(|ui| {
                ui.label("Expiry");
                let before = item.expiry_date.clone();
                if text_field(ui, &mut item.expiry_date, 108.0, "YYYY-MM-DD")
                    && item.expiry_date != before
                {
                    item.expiry_estimated = false;
                }
                if item.category.starts_with("food.")
                    && secondary_button(ui, true, "Estimate")
                        .on_hover_text(
                            "Suggest a labelled rough shelf-life date from purchase date",
                        )
                        .clicked()
                {
                    *estimate = Some(index);
                }
                let (note, color) = match (&item.expiry_date, item.expiry_estimated) {
                    (Some(_), true) => (
                        "Estimated shelf life — replace with package date when unpacked.",
                        theme::warn(),
                    ),
                    (Some(_), false) => ("Entered by you", theme::muted()),
                    (None, _) => (
                        "Optional · receipts never print expiry dates",
                        theme::muted(),
                    ),
                };
                ui.label(RichText::new(note).size(11.5).color(color));
            });

            let mut notes: Vec<String> = problems.iter().map(|p| p.to_string()).collect();
            notes.extend(
                item.uncertainty
                    .iter()
                    .filter(|flag| flag.as_str() != "added during review")
                    .map(|flag| format!("flagged: {flag}")),
            );
            if !notes.is_empty() {
                ui.label(
                    RichText::new(notes.join("  ·  "))
                        .size(12.0)
                        .color(theme::warn()),
                );
            }
        });
}
