use bevy_egui::egui::{self, Color32, RichText, Stroke};
use hungerstrike_core::{estimate_expiry, InventoryAction, LotView};

use super::{
    bold_text, category_label, category_picker, danger_button, days_until_expiry,
    expiry_before_planning_date, expiry_label, hairline_divider, icon_text_button, icons,
    inset_strip, kv_row, money, mono_num, page_heading, pill_badge, plural, primary_cta,
    secondary_button, section_heading, semibold_text, status_banner, studio_card, studio_thin_bar,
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
                    || category_label(&lot.category)
                        .to_ascii_lowercase()
                        .contains(&query)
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
    let win_w = ctx.content_rect().width();
    let compact_win = win_w < 1200.0;
    let left_default = if compact_win { 248.0 } else { 312.0 };
    let right_default = if compact_win { 252.0 } else { 306.0 };

    egui::SidePanel::left("storage_rail")
        .resizable(true)
        .default_width(left_default)
        .width_range(224.0..=420.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::same(12)),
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
        .default_width(right_default)
        .width_range(232.0..=410.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::same(12)),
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
                .fill(theme::chrome())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            let bar_w = ui.available_width();
            let show_hint = bar_w >= 640.0;
            let show_pill = bar_w >= 460.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if show_pill {
                    pill_badge(
                        ui,
                        "3D VIEWPORT",
                        theme::accent_bright(),
                        theme::accent_soft(),
                    );
                }
                if show_hint {
                    ui.label(
                        RichText::new(if bar_w < 790.0 {
                            "Drag orbit · Scroll zoom · Click item"
                        } else {
                            "Drag to orbit · Scroll to zoom · Click appliance door or item"
                        })
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 28.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if icon_text_button(ui, true, icons::Icon::ResetView, "Reset")
                                .on_hover_text("Reset 3D camera yaw, pitch, and zoom [R]")
                                .clicked()
                            {
                                state.reset_camera();
                            }
                            if icon_text_button(ui, true, icons::Icon::ZoomOut, "Out")
                                .on_hover_text("Zoom out [Down Arrow]")
                                .clicked()
                            {
                                state.camera_distance = (state.camera_distance + 0.9).min(15.0);
                            }
                            if icon_text_button(ui, true, icons::Icon::ZoomIn, "In")
                                .on_hover_text("Zoom in [Up Arrow]")
                                .clicked()
                            {
                                state.camera_distance = (state.camera_distance - 0.9).max(5.4);
                            }
                            if icon_text_button(ui, true, icons::Icon::OrbitRight, "Orbit R")
                                .on_hover_text("Orbit kitchen right [Right Arrow]")
                                .clicked()
                            {
                                state.camera_yaw = (state.camera_yaw + 0.32).clamp(-1.45, 1.45);
                            }
                            if icon_text_button(ui, true, icons::Icon::OrbitLeft, "Orbit L")
                                .on_hover_text("Orbit kitchen left [Left Arrow]")
                                .clicked()
                            {
                                state.camera_yaw = (state.camera_yaw - 0.32).clamp(-1.45, 1.45);
                            }
                        },
                    );
                });
            });
        });

    // Floating 3D Viewport HUD strictly clipped and bounded inside the central 3D viewport.
    let viewport_rect = ctx.available_rect();
    if viewport_rect.width() >= 180.0 && viewport_rect.height() >= 120.0 {
        let max_hud_width = (viewport_rect.width() - 28.0).clamp(150.0, 310.0);
        let show_caption = viewport_rect.width() >= 340.0;
        egui::Area::new("scene_caption".into())
            .fixed_pos(viewport_rect.min + egui::vec2(14.0, 12.0))
            .constrain_to(viewport_rect.shrink(6.0))
            .show(ctx, |ui| {
                ui.set_clip_rect(viewport_rect);
                egui::Frame::default()
                    .fill(theme::hud_backdrop())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .shadow(theme::modal_shadow())
                    .corner_radius(9)
                    .inner_margin(egui::Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_max_width(max_hud_width);
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.add(
                            egui::Label::new(semibold_text(
                                match state.zone.as_str() {
                                    "fridge" => "Refrigerator",
                                    "freezer" => "Freezer drawer",
                                    "pantry" => "Pantry cabinet",
                                    _ => "All storage zones",
                                },
                                theme::TYPE_TITLE,
                                theme::text(),
                            ))
                            .wrap(),
                        );
                        if show_caption {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "Illustrative 3D proxies · exact counts in stock rail",
                                    )
                                    .size(theme::TYPE_META)
                                    .color(theme::muted()),
                                )
                                .wrap(),
                            );
                        }
                        if let Some(lot) = state.snapshot.lots.iter().find(|lot| {
                            lot.id == state.lot_id
                                && (state.zone == "all" || lot.zone == state.zone)
                        }) {
                            hairline_divider(ui);
                            ui.horizontal_wrapped(|ui| {
                                pill_badge(
                                    ui,
                                    "SELECTED",
                                    theme::accent_bright(),
                                    theme::accent_soft(),
                                );
                                ui.label(semibold_text(&lot.name, theme::TYPE_BODY, theme::text()));
                                ui.label(mono_num(
                                    format!("{} {}", lot.quantity, lot.unit),
                                    theme::TYPE_META,
                                    theme::muted(),
                                ));
                            });
                        }
                    });
            });
    }
}

fn draw_inventory_rail(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        page_heading(ui, "Kitchen");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::Frame::default()
                .fill(theme::surface())
                .stroke(Stroke::new(1.0_f32, theme::border_subtle()))
                .corner_radius(5)
                .inner_margin(egui::Margin::symmetric(7, 3))
                .show(ui, |ui| {
                    ui.label(mono_num(
                        &state.reference_date,
                        theme::TYPE_MICRO,
                        theme::muted(),
                    ));
                });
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

    // Unified compact stock summary bar (replaces 3 boxed KPI mini-cards).
    ui.add_space(6.0);
    egui::Frame::default()
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.columns(3, |cols| {
                let metrics = [
                    ("Lots", stocked_count.to_string(), theme::text()),
                    (
                        "Use soon",
                        soon_count.to_string(),
                        if soon_count > 0 {
                            theme::warn()
                        } else {
                            theme::success()
                        },
                    ),
                    (
                        "Value",
                        money(state.snapshot.remaining_food_cost_cents),
                        theme::accent_bright(),
                    ),
                ];
                for (idx, (label, val, color)) in metrics.into_iter().enumerate() {
                    cols[idx].spacing_mut().item_spacing.y = 1.0;
                    cols[idx].label(mono_num(val, theme::TYPE_TITLE, color));
                    cols[idx].label(
                        RichText::new(label)
                            .size(theme::TYPE_MICRO)
                            .color(theme::muted()),
                    );
                }
            });
        });

    ui.add_space(10.0);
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
                let btn = egui::Button::new(semibold_text(
                    format!("{name} ({count})"),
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
                    theme::surface()
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        theme::accent()
                    } else {
                        theme::border()
                    },
                ))
                .corner_radius(7)
                .min_size(egui::vec2(cols[col_idx].available_width(), 28.0));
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
        let clear_reserve = if state.stock_search.is_empty() {
            0.0
        } else {
            54.0
        };
        ui.add(
            egui::TextEdit::singleline(&mut state.stock_search)
                .desired_width((ui.available_width() - clear_reserve).max(110.0))
                .hint_text("Filter stock by name or category…"),
        );
        if !state.stock_search.is_empty() && secondary_button(ui, true, "Clear").clicked() {
            state.stock_search.clear();
        }
    });

    ui.add_space(4.0);
    let visible = visible_lots(state);
    ui.horizontal(|ui| {
        ui.label(mono_num(
            plural(visible.len(), "lot", "lots"),
            theme::TYPE_META,
            theme::muted(),
        ));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Soonest expiry first")
                    .size(theme::TYPE_MICRO)
                    .color(theme::muted()),
            );
        });
    });

    if visible.is_empty() {
        inset_strip(ui, theme::surface(), |ui| {
            if !state.stock_search.trim().is_empty() {
                ui.label(semibold_text(
                    "No matching stock lots",
                    theme::TYPE_BODY,
                    theme::text(),
                ));
                ui.label(
                    RichText::new("Clear the search filter or switch to All storage zones.")
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
                ui.add_space(4.0);
                if secondary_button(ui, true, "Reset filters").clicked() {
                    state.stock_search.clear();
                    let _ = state.dispatch(AppAction::SelectZone("all".into()));
                }
            } else {
                ui.label(semibold_text(
                    if state.zone == "all" {
                        "Your kitchen is ready"
                    } else {
                        "This storage zone is empty"
                    },
                    theme::TYPE_TITLE,
                    theme::text(),
                ));
                ui.label(
                    RichText::new(
                        "Scan a receipt photo or paste receipt lines, verify each item, and confirm to stock your kitchen.",
                    )
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_cta(ui, true, "Add receipt").clicked() {
                        let _ = state.dispatch(AppAction::Navigate(Tab::Receipt));
                    }
                    if secondary_button(ui, true, "Try sample receipt")
                        .on_hover_text(
                            "Load a synthetic sample receipt draft to explore the review flow",
                        )
                        .clicked()
                    {
                        if let Err(err) = state.dispatch(AppAction::LoadSampleReceipt) {
                            state.message = err;
                        }
                    }
                });
            }
        });
    }

    let show_zone_pill = state.zone == "all";
    for lot in &visible {
        draw_stock_card(ui, lot, show_zone_pill, state);
        ui.add_space(5.0);
    }

    let lines = state.snapshot.receipt_items.clone();
    if !lines.is_empty() {
        ui.add_space(8.0);
        hairline_divider(ui);
        egui::CollapsingHeader::new("Recategorize confirmed lines")
            .id_salt("kitchen_category_audit")
            .show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "Choose a confirmed receipt line and pick a new spending category. Cross-group moves after stock use or refunds stay blocked.",
                    )
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
                );
                for item in &lines {
                    let is_sel =
                        state.recategorize_line_id.as_deref() == Some(item.line_id.as_str());
                    ui.horizontal(|ui| {
                        if ui.selectable_label(is_sel, &item.name).clicked() {
                            state.recategorize_line_id = Some(item.line_id.clone());
                            state.recategorize_value = item.category.clone();
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                item.net_cents
                                    .map(money)
                                    .unwrap_or_else(|| "unknown".into()),
                                category_label(&item.category)
                            ))
                            .size(theme::TYPE_MICRO)
                            .color(theme::muted()),
                        );
                    });
                }
                if let Some(selected_item) = state
                    .recategorize_line_id
                    .as_deref()
                    .and_then(|id| lines.iter().find(|l| l.line_id == id))
                    .cloned()
                {
                    let line_id = selected_item.line_id.clone();
                    ui.add_space(6.0);
                    let mut cat = state.recategorize_value.clone();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Category")
                                .size(theme::TYPE_META)
                                .color(theme::muted()),
                        );
                        category_picker(
                            ui,
                            ("kitchen_recat_picker", &line_id),
                            &mut cat,
                            (ui.available_width() - 68.0).clamp(140.0, 210.0),
                        );
                    });
                    state.recategorize_value = cat.clone();
                    ui.add_space(4.0);
                    let unchanged = selected_item.category == cat;
                    if primary_cta(ui, !unchanged, "Apply category")
                        .on_hover_text(if unchanged {
                            "Pick a different category to update this line"
                        } else {
                            "Save updated category and log in audit history"
                        })
                        .clicked()
                    {
                        if let Err(err) = state.dispatch(AppAction::RecategorizeLine {
                            line_id,
                            category: cat,
                        }) {
                            state.message = err;
                        }
                    }
                }
            });
    }
}

fn draw_stock_card(ui: &mut egui::Ui, lot: &LotView, show_zone_pill: bool, state: &mut AppState) {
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
        .stroke(Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            stroke_color,
        ))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.label(semibold_text(&lot.name, theme::TYPE_BODY, theme::text()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(mono_num(
                        format!("{} {}", lot.quantity, lot.unit),
                        theme::TYPE_META,
                        if selected {
                            theme::accent_bright()
                        } else {
                            theme::text()
                        },
                    ));
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if show_zone_pill {
                    pill_badge(
                        ui,
                        &lot.zone.to_ascii_uppercase(),
                        theme::info(),
                        theme::info_fill(),
                    );
                }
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
                    pill_badge(ui, "EST", theme::warn(), theme::warn_fill());
                }
                let cost_str = if lot.cost_unknown {
                    "cost unknown".into()
                } else {
                    money(lot.remaining_cost_cents)
                };
                ui.label(mono_num(
                    format!(
                        "{cost_str} · {}",
                        expiry_label(lot.expiry_date.as_deref(), false)
                    ),
                    theme::TYPE_MICRO,
                    theme::muted(),
                ));
            });

            // Signature move: Freshness Horizon bar for dated lots.
            if let Some(d) = days {
                let (frac, bar_color) = if d < 0 {
                    (1.0_f32, theme::danger())
                } else if d <= 3 {
                    (((4 - d) as f32 / 4.0).clamp(0.25, 1.0), theme::warn())
                } else if d <= 7 {
                    (0.45, theme::accent())
                } else {
                    (0.20, theme::success())
                };
                studio_thin_bar(ui, frac, bar_color);
            }
        });

    let response = ui.interact(
        row.response.rect,
        ui.id().with(&lot.id),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            selected,
            format!("{} ({} {})", lot.name, lot.quantity, lot.unit),
        )
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        let _ = state.dispatch(AppAction::SelectLot(lot.id.clone()));
    }
}

fn draw_lot_inspector(ui: &mut egui::Ui, state: &mut AppState) {
    let selected = state
        .snapshot
        .lots
        .iter()
        .find(|lot| lot.id == state.lot_id)
        .cloned();

    // Priority Queue ("Use first") kept crisp & visible above the fold.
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

    if let Some(lot) = selected {
        studio_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                ui.label(bold_text(&lot.name, theme::TYPE_TITLE, theme::text()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &lot.zone.to_ascii_uppercase(),
                        theme::info(),
                        theme::info_fill(),
                    );
                });
            });
            ui.label(mono_num(
                format!("{} {} available", lot.quantity, lot.unit),
                theme::TYPE_BODY,
                theme::accent_bright(),
            ));

            hairline_divider(ui);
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
                ui.add_space(2.0);
                pill_badge(
                    ui,
                    "PAST PLANNING DATE · EXCLUDED FROM MEALS",
                    theme::danger(),
                    theme::danger_fill(),
                );
            }

            let mut action = None;
            hairline_divider(ui);
            ui.label(semibold_text(
                "Use or move stock",
                theme::TYPE_BODY,
                theme::text(),
            ));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Qty")
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut state.quantity)
                        .desired_width(70.0)
                        .hint_text("1"),
                );
                ui.label(
                    RichText::new(&lot.unit)
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
                if secondary_button(ui, true, "All")
                    .on_hover_text("Fill full remaining lot quantity")
                    .clicked()
                {
                    state.quantity = lot.quantity.clone();
                }
            });

            if state.pending_discard_lot.as_deref() == Some(lot.id.as_str()) {
                inset_strip(ui, theme::danger_fill(), |ui| {
                    ui.label(semibold_text(
                        format!(
                            "Discard {} {} of {} as food waste?",
                            state.quantity, lot.unit, lot.name
                        ),
                        theme::TYPE_META,
                        theme::danger(),
                    ));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if danger_button(ui, true, "Confirm discard").clicked() {
                            action = Some(InventoryAction::Discard {
                                lot_id: state.lot_id.clone(),
                                quantity: state.quantity.clone(),
                            });
                            state.pending_discard_lot = None;
                        }
                        if secondary_button(ui, true, "Cancel").clicked() {
                            state.pending_discard_lot = None;
                        }
                    });
                });
            } else {
                ui.columns(2, |cols| {
                    if primary_cta(&mut cols[0], true, "Consume").clicked() {
                        action = Some(InventoryAction::Consume {
                            lot_id: state.lot_id.clone(),
                            quantity: state.quantity.clone(),
                        });
                    }
                    if secondary_button(&mut cols[1], true, "Discard").clicked() {
                        state.pending_discard_lot = Some(lot.id.clone());
                    }
                });
            }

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
                    let enabled = !active;
                    cols[idx].spacing_mut().button_padding = egui::vec2(5.0, 5.0);
                    let fg = if enabled {
                        theme::text()
                    } else {
                        theme::disabled_text()
                    };
                    let btn = egui::Button::new(semibold_text(label, theme::TYPE_META, fg))
                        .fill(if enabled {
                            theme::surface_2()
                        } else {
                            theme::panel()
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if enabled {
                                theme::border()
                            } else {
                                theme::border_subtle()
                            },
                        ))
                        .corner_radius(7)
                        .min_size(egui::vec2(cols[idx].available_width(), 28.0))
                        .wrap_mode(egui::TextWrapMode::Truncate)
                        .sense(if enabled {
                            egui::Sense::click()
                        } else {
                            egui::Sense::hover()
                        });
                    let resp = cols[idx].add(btn).on_hover_text(if active {
                        "Already in this zone"
                    } else {
                        "Move this lot here"
                    });
                    if enabled && resp.clicked() {
                        action = Some(InventoryAction::Move {
                            lot_id: state.lot_id.clone(),
                            zone: zone.into(),
                        });
                    }
                }
            });

            hairline_divider(ui);
            ui.label(semibold_text(
                "Expiry date",
                theme::TYPE_BODY,
                theme::text(),
            ));
            ui.label(
                RichText::new(if lot.expiry_estimated {
                    "Rough estimate — replace with package date when checked."
                } else if lot.expiry_date.is_some() {
                    "Package date entered by you."
                } else {
                    "Unknown — receipts do not print expiry dates."
                })
                .size(theme::TYPE_META)
                .color(if lot.expiry_estimated {
                    theme::warn()
                } else {
                    theme::muted()
                }),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.expiry_text)
                        .desired_width(106.0)
                        .hint_text("YYYY-MM-DD"),
                );
                let trimmed = state.expiry_text.trim();
                let current = lot.expiry_date.as_deref().unwrap_or("");
                let can_save_date = !trimmed.is_empty() && trimmed != current;
                if secondary_button(ui, can_save_date, "Save date")
                    .on_hover_text(if trimmed.is_empty() {
                        "Enter a package date (YYYY-MM-DD) before saving"
                    } else if !can_save_date {
                        "This expiry date is already saved on the lot"
                    } else {
                        "Save entered package expiry date"
                    })
                    .clicked()
                {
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
                if secondary_button(ui, lot.expiry_date.is_some(), "Clear date")
                    .on_hover_text(if lot.expiry_date.is_some() {
                        "Remove expiry date from this lot"
                    } else {
                        "No expiry date is set"
                    })
                    .clicked()
                {
                    action = Some(InventoryAction::SetExpiry {
                        lot_id: state.lot_id.clone(),
                        expiry_date: None,
                        estimated: false,
                    });
                }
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
        });
    } else {
        studio_card(ui, |ui| {
            section_heading(ui, "Selected item");
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Click a 3D item inside the open appliance or select any row on the left (J / K keys cycle lots).",
                )
                .size(theme::TYPE_META)
                .color(theme::muted()),
            );
        });
    }

    ui.add_space(10.0);
    studio_card(ui, |ui| {
        ui.horizontal(|ui| {
            section_heading(ui, "Use first");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill_badge(
                    ui,
                    &format!("{} DUE IN 3D", use_soon.len()),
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
        ui.add_space(4.0);
        if use_soon.is_empty() {
            ui.label(
                RichText::new("No dated items expiring within the next 3 days.")
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
            );
        } else {
            let mut select = None;
            for lot in &use_soon {
                let days = days_until_expiry(lot.expiry_date.as_deref(), &state.reference_date)
                    .unwrap_or(0);
                ui.horizontal(|ui| {
                    if ui
                        .link(semibold_text(
                            &lot.name,
                            theme::TYPE_BODY,
                            theme::accent_bright(),
                        ))
                        .on_hover_text("Inspect this lot")
                        .clicked()
                    {
                        select = Some(lot.id.clone());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(mono_num(
                            format!(
                                "{} ({}d)",
                                expiry_label(lot.expiry_date.as_deref(), false),
                                days
                            ),
                            theme::TYPE_MICRO,
                            theme::warn(),
                        ));
                    });
                });
            }
            if let Some(id) = select {
                let _ = state.dispatch(AppAction::SelectLot(id));
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Dates are planning cues; always check food condition before cooking.")
                .size(theme::TYPE_MICRO)
                .color(theme::muted()),
        );
    });
}
