use bevy_egui::egui::{self, Color32, RichText};
use hungerstrike_core::{estimate_expiry, recategorize_item, InventoryAction, LotView};

use super::{
    days_until_expiry, expiry_before_planning_date, expiry_label, kv_row, money, pill_badge,
    primary_cta, secondary_button, section_eyebrow, status_banner, studio_card, subtle_card,
};
use crate::{theme, AppAction, AppState, Tab};

pub(super) fn visible_lots(state: &AppState) -> Vec<LotView> {
    let query = state.stock_search.trim().to_ascii_lowercase();
    let mut visible: Vec<_> = state
        .snapshot
        .lots
        .iter()
        .filter(|lot| {
            lot.quantity != "0"
                && (state.zone == "all" || lot.zone == state.zone)
                && (query.is_empty()
                    || lot.name.to_ascii_lowercase().contains(&query)
                    || lot.category.to_ascii_lowercase().contains(&query)
                    || lot.zone.to_ascii_lowercase().contains(&query))
        })
        .cloned()
        .collect();
    // Soonest-dated stock first; undated stock keeps receipt order at the end.
    visible.sort_by_key(|lot| (lot.expiry_date.is_none(), lot.expiry_date.clone()));
    visible
}

pub(super) fn cycle_visible_lot(state: &mut AppState, delta: i32) {
    let visible = visible_lots(state);
    if visible.is_empty() {
        return;
    }
    let current = visible.iter().position(|lot| lot.id == state.lot_id);
    let next_index = match current {
        Some(idx) => (idx as i32 + delta).rem_euclid(visible.len() as i32) as usize,
        None => {
            if delta >= 0 {
                0
            } else {
                visible.len() - 1
            }
        }
    };
    let _ = state.dispatch(AppAction::SelectLot(visible[next_index].id.clone()));
}

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    egui::SidePanel::left("storage_rail")
        .resizable(true)
        .default_width(324.0)
        .width_range(260.0..=440.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            if !state.message.is_empty() {
                status_banner(ui, &state.message);
                ui.add_space(8.0);
            }
            egui::ScrollArea::vertical()
                .id_salt("kitchen_left_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| draw_inventory_rail(ui, state));
        });

    egui::SidePanel::right("lot_details")
        .resizable(true)
        .default_width(316.0)
        .width_range(260.0..=430.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("kitchen_right_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| draw_lot_inspector(ui, state));
        });

    egui::TopBottomPanel::bottom("scene_studio_toolbar")
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .inner_margin(egui::Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                pill_badge(
                    ui,
                    "3D VIEWPORT",
                    theme::accent_bright(),
                    theme::accent_soft(),
                );
                ui.label(
                    RichText::new("Drag to orbit · Scroll to zoom · Click appliance door or item")
                        .size(12.0)
                        .color(theme::muted()),
                );
                ui.separator();
                if secondary_button(ui, true, "⟲ Orbit L").clicked() {
                    state.camera_yaw = (state.camera_yaw - 0.32).clamp(-1.45, 1.45);
                }
                if secondary_button(ui, true, "⟳ Orbit R").clicked() {
                    state.camera_yaw = (state.camera_yaw + 0.32).clamp(-1.45, 1.45);
                }
                if secondary_button(ui, true, "Zoom +").clicked() {
                    state.camera_distance = (state.camera_distance - 0.9).max(5.4);
                }
                if secondary_button(ui, true, "Zoom −").clicked() {
                    state.camera_distance = (state.camera_distance + 0.9).min(15.0);
                }
                if secondary_button(ui, true, "Reset [R]")
                    .on_hover_text("Reset 3D camera yaw, pitch, and zoom")
                    .clicked()
                {
                    state.reset_camera();
                }
            });
        });

    // Floating 3D Viewport HUD card bounded strictly inside the central 3D viewport rectangle.
    let viewport_rect = ctx.available_rect();
    let max_hud_width = (viewport_rect.width() - 28.0).max(160.0);
    egui::Area::new("scene_caption".into())
        .fixed_pos(viewport_rect.min + egui::vec2(14.0, 12.0))
        .show(ctx, |ui| {
            egui::Frame::default()
                .fill(theme::hud_backdrop())
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .corner_radius(9)
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_max_width(max_hud_width);
                    section_eyebrow(ui, "KITCHEN  /  3D STORAGE VIEW");
                    ui.label(
                        RichText::new(match state.zone.as_str() {
                            "fridge" => "Refrigerator",
                            "freezer" => "Freezer Drawer",
                            "pantry" => "Pantry Cabinet",
                            _ => "All Storage Zones",
                        })
                        .size(18.0)
                        .strong()
                        .color(theme::text()),
                    );
                    ui.label(
                        RichText::new("Illustrative 3D proxies · exact quantities in stock rail")
                            .size(11.5)
                            .color(theme::muted()),
                    );
                    if let Some(lot) = state.snapshot.lots.iter().find(|lot| {
                        lot.id == state.lot_id && (state.zone == "all" || lot.zone == state.zone)
                    }) {
                        ui.separator();
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                "SELECTED",
                                theme::accent_bright(),
                                theme::accent_soft(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} · {} {}",
                                    lot.name, lot.quantity, lot.unit
                                ))
                                .size(13.0)
                                .strong()
                                .color(theme::text()),
                            );
                        });
                    }
                });
        });
}

fn draw_inventory_rail(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "INVENTORY  /  CONFIRMED STOCK");
    ui.horizontal(|ui| {
        ui.heading("Your kitchen");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            pill_badge(ui, &state.reference_date, theme::muted(), theme::surface());
        });
    });

    let all_active: Vec<_> = state
        .snapshot
        .lots
        .iter()
        .filter(|lot| lot.quantity != "0")
        .collect();
    let stocked_count = all_active.len();
    let fridge_count = all_active.iter().filter(|lot| lot.zone == "fridge").count();
    let freezer_count = all_active
        .iter()
        .filter(|lot| lot.zone == "freezer")
        .count();
    let pantry_count = all_active.iter().filter(|lot| lot.zone == "pantry").count();
    let soon_count = all_active
        .iter()
        .filter(|lot| {
            days_until_expiry(lot.expiry_date.as_deref(), &state.reference_date)
                .is_some_and(|days| (0..=3).contains(&days))
        })
        .count();

    ui.add_space(4.0);
    ui.columns(3, |cols| {
        for (col, label, val, color) in [
            (
                &mut cols[0],
                "LOTS",
                stocked_count.to_string(),
                theme::text(),
            ),
            (
                &mut cols[1],
                "USE SOON",
                soon_count.to_string(),
                if soon_count > 0 {
                    theme::warn()
                } else {
                    theme::success()
                },
            ),
            (
                &mut cols[2],
                "VALUE",
                money(state.snapshot.remaining_food_cost_cents),
                theme::accent(),
            ),
        ] {
            egui::Frame::default()
                .fill(theme::surface())
                .stroke(egui::Stroke::new(1.0, theme::border()))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(8, 7))
                .show(col, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(val).size(16.5).strong().color(color));
                    ui.label(
                        RichText::new(label)
                            .size(10.0)
                            .strong()
                            .color(theme::muted()),
                    );
                });
        }
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new("STORAGE ZONE")
            .size(10.5)
            .strong()
            .color(theme::muted()),
    );
    ui.columns(2, |cols| {
        for (col_idx, zones) in [
            [
                ("all", "All", stocked_count, "A"),
                ("fridge", "Fridge", fridge_count, "F"),
            ],
            [
                ("freezer", "Freezer", freezer_count, "Z"),
                ("pantry", "Pantry", pantry_count, "P"),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            for (zone, name, count, key_hint) in zones {
                let selected = state.zone == zone;
                let btn = egui::Button::new(
                    RichText::new(format!("{name} ({count})"))
                        .size(13.0)
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            theme::text()
                        })
                        .strong(),
                )
                .fill(if selected {
                    theme::accent_fill()
                } else {
                    theme::surface()
                })
                .stroke(egui::Stroke::new(
                    1.0,
                    if selected {
                        theme::accent()
                    } else {
                        theme::border()
                    },
                ))
                .corner_radius(7)
                .min_size(egui::vec2(cols[col_idx].available_width(), 30.0));
                if cols[col_idx]
                    .add(btn)
                    .on_hover_text(format!("Focus {name} storage [{key_hint}]"))
                    .clicked()
                {
                    let _ = state.dispatch(AppAction::SelectZone(zone.into()));
                }
                cols[col_idx].add_space(4.0);
            }
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.stock_search)
                .desired_width(
                    (ui.available_width()
                        - if state.stock_search.is_empty() {
                            0.0
                        } else {
                            56.0
                        })
                    .max(120.0),
                )
                .hint_text("Filter stock by name or category…"),
        );
        if !state.stock_search.is_empty() && secondary_button(ui, true, "Clear").clicked() {
            state.stock_search.clear();
        }
    });

    ui.add_space(4.0);
    let visible = visible_lots(state);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} confirmed lot(s)", visible.len()))
                .size(12.0)
                .color(theme::muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Sorted soonest-first")
                    .size(11.0)
                    .color(theme::muted()),
            );
        });
    });

    if visible.is_empty() {
        subtle_card(ui, |ui| {
            if !state.stock_search.trim().is_empty() {
                ui.label(RichText::new("No matching stock lots").strong());
                ui.label(
                    RichText::new("Clear the search filter or switch to All storage zones.")
                        .size(12.5)
                        .color(theme::muted()),
                );
                if secondary_button(ui, true, "Reset filters").clicked() {
                    state.stock_search.clear();
                    let _ = state.dispatch(AppAction::SelectZone("all".into()));
                }
            } else {
                ui.label(
                    RichText::new(if state.zone == "all" {
                        "Your kitchen is ready"
                    } else {
                        "This storage zone is empty"
                    })
                    .strong(),
                );
                ui.label(
                    RichText::new(
                        "Scan a receipt photo or paste receipt lines, verify each item, and confirm to stock your kitchen.",
                    )
                    .size(12.5)
                    .color(theme::muted()),
                );
                ui.add_space(4.0);
                if primary_cta(ui, true, "+ Add Receipt").clicked() {
                    let _ = state.dispatch(AppAction::Navigate(Tab::Receipt));
                }
            }
        });
    }

    for lot in &visible {
        draw_stock_card(ui, lot, state);
        ui.add_space(4.0);
    }

    ui.add_space(8.0);
    ui.separator();
    egui::CollapsingHeader::new("Audit & edit spending categories")
        .id_salt("kitchen_category_audit")
        .show(ui, |ui| {
            ui.label(
                RichText::new(
                    "Select a confirmed receipt line to recategorize it. Cross-group moves after stock use or linked refunds remain blocked.",
                )
                .size(12.0)
                .color(theme::muted()),
            );
            let lines = state.snapshot.receipt_items.clone();
            if lines.is_empty() {
                ui.label(RichText::new("No confirmed receipt lines yet.").size(12.0).color(theme::muted()));
            }
            for item in &lines {
                let is_sel = state.category.starts_with(&format!("{}|", item.line_id));
                ui.horizontal(|ui| {
                    if ui.selectable_label(is_sel, &item.name).clicked() {
                        state.category = format!("{}|{}", item.line_id, item.category);
                    }
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            item.net_cents
                                .map(money)
                                .unwrap_or_else(|| "cost unknown".into()),
                            item.category
                        ))
                        .size(12.0)
                        .color(theme::muted()),
                    );
                });
            }
            if let Some((line_id, category)) = state.category.clone().split_once('|') {
                let line_id = line_id.to_string();
                let mut new_category = category.to_string();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Category");
                    ui.text_edit_singleline(&mut new_category);
                });
                state.category = format!("{line_id}|{new_category}");
                if secondary_button(ui, true, "Apply category").clicked() {
                    let result = state
                        .store
                        .lock()
                        .map_err(|e| e.to_string())
                        .and_then(|mut store| recategorize_item(&mut store, &line_id, &new_category));
                    state.message = match result {
                        Ok(()) => {
                            let _ = state.refresh();
                            "Category updated and recorded in audit trail.".into()
                        }
                        Err(e) => e,
                    };
                }
            }
        });
}

fn draw_stock_card(ui: &mut egui::Ui, lot: &LotView, state: &mut AppState) {
    let selected = state.lot_id == lot.id;
    let days = days_until_expiry(lot.expiry_date.as_deref(), &state.reference_date);
    let expired = expiry_before_planning_date(lot.expiry_date.as_deref(), &state.reference_date);
    let urgent = days.is_some_and(|d| (0..=3).contains(&d));

    let stroke_color = if selected {
        theme::accent()
    } else if expired {
        theme::danger()
    } else if urgent {
        theme::warn()
    } else {
        theme::border()
    };
    let fill_color = if selected {
        theme::accent_soft()
    } else {
        theme::surface()
    };

    let row = egui::Frame::default()
        .fill(fill_color)
        .stroke(egui::Stroke::new(
            if selected { 1.5 } else { 1.0 },
            stroke_color,
        ))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&lot.name)
                        .size(14.5)
                        .strong()
                        .color(theme::text()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} {}", lot.quantity, lot.unit))
                            .size(13.5)
                            .strong()
                            .color(if selected {
                                theme::accent_bright()
                            } else {
                                theme::text()
                            }),
                    );
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                pill_badge(
                    ui,
                    &lot.zone.to_ascii_uppercase(),
                    theme::info(),
                    theme::info_fill(),
                );
                if expired {
                    pill_badge(ui, "PAST DATE", theme::danger(), theme::danger_fill());
                } else if let Some(d) = days.filter(|d| (0..=3).contains(d)) {
                    let tag = if d == 0 {
                        "TODAY".to_string()
                    } else {
                        format!("{d}D LEFT")
                    };
                    pill_badge(ui, &tag, theme::warn(), theme::warn_fill());
                }
                if lot.expiry_estimated {
                    pill_badge(ui, "ESTIMATE", theme::warn(), theme::warn_fill());
                }
                let cost_str = if lot.cost_unknown {
                    "cost unknown".into()
                } else {
                    money(lot.remaining_cost_cents)
                };
                ui.label(
                    RichText::new(format!(
                        "{cost_str} · {}",
                        expiry_label(lot.expiry_date.as_deref(), false)
                    ))
                    .size(11.5)
                    .color(theme::muted()),
                );
            });
        });

    let response = ui.interact(
        row.response.rect,
        ui.id().with(&lot.id),
        egui::Sense::click(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        let _ = state.dispatch(AppAction::SelectLot(lot.id.clone()));
    }
}

fn draw_lot_inspector(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "STOCK  /  INSPECTOR");
    ui.heading("Selected item");
    ui.add_space(4.0);

    let selected = state
        .snapshot
        .lots
        .iter()
        .find(|lot| lot.id == state.lot_id)
        .cloned();

    if let Some(lot) = selected {
        studio_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&lot.name).size(19.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &lot.zone.to_ascii_uppercase(),
                        theme::info(),
                        theme::info_fill(),
                    );
                });
            });
            ui.label(
                RichText::new(format!("{} {} available", lot.quantity, lot.unit))
                    .size(14.0)
                    .color(theme::accent_bright()),
            );
            ui.separator();
            kv_row(
                ui,
                "Remaining cost",
                if lot.cost_unknown {
                    "unknown".into()
                } else {
                    money(lot.remaining_cost_cents)
                },
            );
            kv_row(ui, "Purchased", lot.purchase_date.clone());
            kv_row(
                ui,
                "Use by",
                expiry_label(lot.expiry_date.as_deref(), lot.expiry_estimated),
            );
            kv_row(ui, "Receipt ID", lot.source_receipt_id.clone());
            if expiry_before_planning_date(lot.expiry_date.as_deref(), &state.reference_date) {
                ui.add_space(4.0);
                pill_badge(
                    ui,
                    "PAST PLANNING DATE · EXCLUDED FROM MEALS",
                    theme::danger(),
                    theme::danger_fill(),
                );
            }
        });

        ui.add_space(8.0);
        let mut action = None;

        studio_card(ui, |ui| {
            section_eyebrow(ui, "CONSUME OR DISCARD");
            ui.horizontal(|ui| {
                ui.label("Quantity");
                ui.add(
                    egui::TextEdit::singleline(&mut state.quantity)
                        .desired_width(82.0)
                        .hint_text("1"),
                );
                ui.label(RichText::new(&lot.unit).size(12.5).color(theme::muted()));
                if secondary_button(ui, true, "All")
                    .on_hover_text("Fill full remaining lot quantity")
                    .clicked()
                {
                    state.quantity = lot.quantity.clone();
                }
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                if primary_cta(&mut cols[0], true, "Consume").clicked() {
                    action = Some(InventoryAction::Consume {
                        lot_id: state.lot_id.clone(),
                        quantity: state.quantity.clone(),
                    });
                }
                if secondary_button(&mut cols[1], true, "Discard").clicked() {
                    action = Some(InventoryAction::Discard {
                        lot_id: state.lot_id.clone(),
                        quantity: state.quantity.clone(),
                    });
                }
            });

            ui.add_space(8.0);
            ui.separator();
            section_eyebrow(ui, "MOVE TO ZONE");
            ui.columns(3, |cols| {
                for (idx, (zone, label)) in [
                    ("fridge", "Fridge"),
                    ("freezer", "Freezer"),
                    ("pantry", "Pantry"),
                ]
                .into_iter()
                .enumerate()
                {
                    let active = lot.zone == zone;
                    if secondary_button(&mut cols[idx], !active, label).clicked() {
                        action = Some(InventoryAction::Move {
                            lot_id: state.lot_id.clone(),
                            zone: zone.into(),
                        });
                    }
                }
            });
        });

        ui.add_space(8.0);
        studio_card(ui, |ui| {
            section_eyebrow(ui, "EXPIRY DATE");
            ui.label(
                RichText::new(if lot.expiry_estimated {
                    "Rough shelf-life estimate. Replace with package date when checked."
                } else if lot.expiry_date.is_some() {
                    "Package date entered by you."
                } else {
                    "Unknown — receipts do not print expiry dates."
                })
                .size(12.0)
                .color(if lot.expiry_estimated {
                    theme::warn()
                } else {
                    theme::muted()
                }),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.expiry_text)
                        .desired_width(114.0)
                        .hint_text("YYYY-MM-DD"),
                );
                if primary_cta(ui, true, "Save date").clicked() {
                    action = Some(InventoryAction::SetExpiry {
                        lot_id: state.lot_id.clone(),
                        expiry_date: Some(state.expiry_text.clone()),
                        estimated: false,
                    });
                }
            });
            ui.horizontal_wrapped(|ui| {
                let estimate = estimate_expiry(
                    &lot.name,
                    &lot.category,
                    Some(lot.zone.as_str()),
                    &lot.purchase_date,
                );
                if secondary_button(ui, estimate.is_some(), "Use estimate")
                    .on_hover_text(
                        estimate
                            .as_ref()
                            .map(|est| est.basis.clone())
                            .unwrap_or_else(|| "No estimate rule for this item".into()),
                    )
                    .clicked()
                {
                    if let Some(estimate) = estimate {
                        action = Some(InventoryAction::SetExpiry {
                            lot_id: state.lot_id.clone(),
                            expiry_date: Some(estimate.date),
                            estimated: true,
                        });
                    }
                }
                if secondary_button(ui, lot.expiry_date.is_some(), "Clear date").clicked() {
                    action = Some(InventoryAction::SetExpiry {
                        lot_id: state.lot_id.clone(),
                        expiry_date: None,
                        estimated: false,
                    });
                }
            });
        });

        if let Some(action) = action {
            match state.dispatch(AppAction::Inventory(action)) {
                Ok(()) => {
                    state.expiry_text = state
                        .snapshot
                        .lots
                        .iter()
                        .find(|lot| lot.id == state.lot_id)
                        .and_then(|lot| lot.expiry_date.clone())
                        .unwrap_or_default();
                }
                Err(error) => state.message = error,
            }
        }
    } else {
        subtle_card(ui, |ui| {
            ui.label(RichText::new("No stock lot selected").size(15.0).strong());
            ui.label(
                RichText::new(
                    "Click a 3D item inside the open appliance or select any row in the left inventory rail (J / K keys cycle lots).",
                )
                .size(12.5)
                .color(theme::muted()),
            );
        });
    }

    ui.add_space(12.0);
    let mut use_soon: Vec<_> = state
        .snapshot
        .lots
        .iter()
        .filter(|lot| lot.quantity != "0" && (state.zone == "all" || lot.zone == state.zone))
        .filter(|lot| {
            days_until_expiry(lot.expiry_date.as_deref(), &state.reference_date)
                .is_some_and(|days| (0..=3).contains(&days))
        })
        .cloned()
        .collect();
    use_soon.sort_by(|a, b| a.expiry_date.cmp(&b.expiry_date));

    studio_card(ui, |ui| {
        ui.horizontal(|ui| {
            section_eyebrow(ui, "PRIORITY QUEUE");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill_badge(
                    ui,
                    &format!("{} DUE ≤3D", use_soon.len()),
                    if use_soon.is_empty() {
                        theme::success()
                    } else {
                        theme::warn()
                    },
                    if use_soon.is_empty() {
                        theme::success_fill()
                    } else {
                        theme::warn_fill()
                    },
                );
            });
        });
        ui.label(RichText::new("Use first").size(16.0).strong());
        if use_soon.is_empty() {
            ui.label(
                RichText::new("No dated items expiring within the next 3 days.")
                    .size(12.5)
                    .color(theme::muted()),
            );
        } else {
            let mut select = None;
            for lot in &use_soon {
                if ui
                    .link(format!(
                        "{}  ·  {}",
                        lot.name,
                        expiry_label(lot.expiry_date.as_deref(), lot.expiry_estimated)
                    ))
                    .on_hover_text("Inspect this lot")
                    .clicked()
                {
                    select = Some(lot.id.clone());
                }
            }
            if let Some(id) = select {
                let _ = state.dispatch(AppAction::SelectLot(id));
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Dates are planning cues; always check food condition before cooking.")
                .size(11.5)
                .color(theme::muted()),
        );
    });
}
