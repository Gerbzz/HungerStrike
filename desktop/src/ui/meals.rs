use bevy_egui::egui::{self, Color32, RichText, Stroke};
use hungerstrike_core::MealSuggestion;

use super::{
    bold_text, danger_button, hairline_divider, inset_strip, kv_row, money, mono_num, page_heading,
    pill_badge, plural, primary_cta, secondary_button, section_heading, semibold_text,
    status_banner, studio_card, studio_thin_bar,
};
use crate::{theme, AppAction, AppState, MealFilter};

pub(super) fn in_meal_filter(meal: &MealSuggestion, filter: MealFilter) -> bool {
    match filter {
        MealFilter::CookNow => meal.available,
        MealFilter::UseSoon => meal.available && !meal.soon_expiring.is_empty(),
        MealFilter::PlanNext => !meal.available,
    }
}

pub(super) fn effective_selected_meal<'a>(
    suggestions: &'a [MealSuggestion],
    filter: MealFilter,
    selected_id: Option<&str>,
) -> Option<&'a MealSuggestion> {
    selected_id
        .and_then(|id| {
            suggestions
                .iter()
                .find(|meal| meal.id == id && in_meal_filter(meal, filter))
        })
        .or_else(|| suggestions.iter().find(|meal| in_meal_filter(meal, filter)))
}

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    let win_w = ctx.content_rect().width();
    let inspector_default = if win_w < 1180.0 { 320.0 } else { 374.0 };

    egui::SidePanel::right("meal_details")
        .resizable(true)
        .default_width(inspector_default)
        .width_range(290.0..=500.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("meals_inspector_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| draw_meal_and_shopping_inspector(ui, state));
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::default()
                .fill(theme::bg())
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("meals_main_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    if !state.message.is_empty() {
                        status_banner(ui, &state.message);
                        ui.add_space(10.0);
                    }
                    draw_meals_list(ui, state);
                });
        });
}

fn draw_meals_list(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal_wrapped(|ui| {
        page_heading(ui, "Meals from your kitchen");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let date_valid = state.sync_planning_date_input();
            if !date_valid {
                ui.label(
                    RichText::new("Use YYYY-MM-DD")
                        .size(theme::TYPE_MICRO)
                        .color(theme::warn()),
                );
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut state.planning_date_input)
                        .desired_width(106.0)
                        .hint_text("YYYY-MM-DD"),
                )
                .changed()
            {
                state.sync_planning_date_input();
            }
            ui.label(
                RichText::new("Planning date")
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
            );
        });
    });
    ui.label(
        RichText::new(format!(
            "Matches {} bundled recipes against confirmed fridge, freezer, and pantry stock (as of {}).",
            state.recipes.len(),
            state.reference_date
        ))
        .size(theme::TYPE_BODY)
        .color(theme::muted()),
    );
    ui.add_space(10.0);

    let suggestions = state.cached_meals.clone();
    let cook_count = suggestions.iter().filter(|meal| meal.available).count();
    let soon_count = suggestions
        .iter()
        .filter(|meal| meal.available && !meal.soon_expiring.is_empty())
        .count();
    let plan_count = suggestions.len().saturating_sub(cook_count);

    studio_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (label, filter, count) in [
                ("Cook now", MealFilter::CookNow, cook_count),
                ("Use soon", MealFilter::UseSoon, soon_count),
                ("Plan next", MealFilter::PlanNext, plan_count),
            ] {
                let selected = state.meal_filter == filter;
                let btn = egui::Button::new(semibold_text(
                    format!("{label} ({count})"),
                    theme::TYPE_BODY,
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
                .corner_radius(7)
                .min_size(egui::vec2(118.0, 30.0));
                if ui.add(btn).clicked() {
                    state.meal_filter = filter;
                    state.selected_recipe_id = None;
                    state.pending_cook_recipe = None;
                }
            }

            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut state.meal_search)
                    .desired_width((ui.available_width() - 62.0).clamp(130.0, 240.0))
                    .hint_text("Search recipe or ingredient…"),
            );
            if !state.meal_search.is_empty() && secondary_button(ui, true, "Clear").clicked() {
                state.meal_search.clear();
            }
        });

        state
            .batch_recipe_ids
            .retain(|id| state.recipes.iter().any(|recipe| &recipe.id == id));
        let batch: Vec<_> = state
            .recipes
            .iter()
            .filter(|recipe| state.batch_recipe_ids.contains(&recipe.id))
            .cloned()
            .collect();

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if primary_cta(
                ui,
                !batch.is_empty(),
                format!("Add selected meals to shopping list ({})", batch.len()),
            )
            .on_hover_text(if batch.is_empty() {
                "Tick Batch on one or more recipe cards first"
            } else {
                "Combine missing ingredients across all ticked recipes"
            })
            .clicked()
            {
                if let Err(error) = state.dispatch(AppAction::AddMissingBatch(batch)) {
                    state.message = error;
                }
            }
            if !state.batch_recipe_ids.is_empty()
                && secondary_button(ui, true, "Clear selection").clicked()
            {
                state.batch_recipe_ids.clear();
            }
            ui.label(
                RichText::new("Tick Batch across tabs to combine missing grocery quantities.")
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
            );
        });
    });

    if state.meal_filter == MealFilter::UseSoon {
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Dates are user-entered planning cues. Always check food condition before cooking.",
            )
            .size(theme::TYPE_META)
            .color(theme::warn()),
        );
    }

    ui.add_space(10.0);
    let query = state.meal_search.trim().to_ascii_lowercase();
    let visible: Vec<_> = suggestions
        .iter()
        .filter(|meal| in_meal_filter(meal, state.meal_filter))
        .filter(|meal| {
            query.is_empty()
                || meal.name.to_ascii_lowercase().contains(&query)
                || meal
                    .ingredients
                    .iter()
                    .any(|ing| ing.name.to_ascii_lowercase().contains(&query))
        })
        .collect();

    let selected_id = effective_selected_meal(
        &suggestions,
        state.meal_filter,
        state.selected_recipe_id.as_deref(),
    )
    .map(|meal| meal.id.clone());

    if visible.is_empty() {
        studio_card(ui, |ui| {
            ui.label(semibold_text(
                if !query.is_empty() {
                    "No recipes match your search filter"
                } else {
                    match state.meal_filter {
                        MealFilter::CookNow => "No complete recipe ready from usable stock",
                        MealFilter::UseSoon => "No ready recipe uses stock expiring within 3 days",
                        MealFilter::PlanNext => "Every bundled recipe is already covered by stock",
                    }
                },
                theme::TYPE_TITLE,
                theme::text(),
            ));
            if state.meal_filter == MealFilter::CookNow && query.is_empty() {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "Switch to Plan next to inspect recipes ranked by fewest missing ingredients.",
                    )
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
                );
                ui.add_space(6.0);
                if secondary_button(ui, true, "Switch to Plan next").clicked() {
                    state.meal_filter = MealFilter::PlanNext;
                }
            }
        });
    }

    for meal in visible {
        draw_meal_card(
            ui,
            meal,
            selected_id.as_deref() == Some(meal.id.as_str()),
            state,
        );
        ui.add_space(6.0);
    }
}

fn draw_meal_card(ui: &mut egui::Ui, meal: &MealSuggestion, selected: bool, state: &mut AppState) {
    let have = meal
        .ingredients
        .iter()
        .filter(|item| item.missing_quantity == "0")
        .count();
    let total_ing = meal.ingredients.len();
    let cost = meal
        .estimate_cents
        .map(money)
        .unwrap_or_else(|| "unknown".into());

    let stroke = if selected {
        Stroke::new(1.5_f32, theme::accent())
    } else {
        Stroke::new(1.0_f32, theme::border())
    };
    let fill = if selected {
        theme::accent_soft()
    } else {
        theme::surface()
    };

    let mut batch_toggled = false;
    let frame = egui::Frame::default()
        .fill(fill)
        .stroke(stroke)
        .shadow(theme::card_shadow())
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.label(bold_text(&meal.name, theme::TYPE_TITLE, theme::text()));
                if meal.available {
                    pill_badge(ui, "READY TO COOK", theme::success(), theme::success_fill());
                } else {
                    pill_badge(
                        ui,
                        &format!("{}% ON HAND", meal.stock_coverage_percent),
                        theme::accent_bright(),
                        theme::panel(),
                    );
                }
                if !meal.soon_expiring.is_empty() {
                    pill_badge(ui, "USES SOON", theme::warn(), theme::warn_fill());
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut planned = state.batch_recipe_ids.contains(&meal.id);
                    if ui.checkbox(&mut planned, "Batch").changed() {
                        batch_toggled = true;
                        if planned {
                            state.batch_recipe_ids.insert(meal.id.clone());
                        } else {
                            state.batch_recipe_ids.remove(&meal.id);
                        }
                    }
                    if selected {
                        pill_badge(ui, "INSPECTING", theme::accent_bright(), theme::panel());
                    }
                });
            });

            let frac = (meal.stock_coverage_percent as f32 / 100.0).clamp(0.0, 1.0);
            studio_thin_bar(
                ui,
                frac,
                if meal.available {
                    theme::success()
                } else {
                    theme::accent()
                },
            );

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} serving{} · {have}/{total_ing} ingredients on hand · stock cost {cost}",
                        meal.servings,
                        if meal.servings == 1 { "" } else { "s" },
                    ))
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
                );
            });

            if !meal.available {
                let missing: Vec<_> = meal
                    .ingredients
                    .iter()
                    .filter(|ingredient| ingredient.missing_quantity != "0")
                    .collect();
                let preview = missing
                    .iter()
                    .take(3)
                    .map(|ingredient| {
                        format!(
                            "{} {} {}",
                            ingredient.missing_quantity, ingredient.unit, ingredient.name
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.label(semibold_text(
                    if missing.len() > 3 {
                        format!("Missing: {preview}, +{} more", missing.len() - 3)
                    } else {
                        format!("Missing: {preview}")
                    },
                    theme::TYPE_META,
                    theme::accent_bright(),
                ));
            } else if !meal.soon_expiring.is_empty() {
                ui.label(semibold_text(
                    format!("Prioritizes: {}", meal.soon_expiring.join(", ")),
                    theme::TYPE_META,
                    theme::warn(),
                ));
            }
        });

    // Full-row clickable card (matching Kitchen stock cards) without hijacking the Batch checkbox.
    let card_resp = ui.interact(
        frame.response.rect,
        ui.id().with(("meal_card", &meal.id)),
        egui::Sense::click(),
    );
    card_resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            selected,
            format!("{} ({}% on hand)", meal.name, meal.stock_coverage_percent),
        )
    });
    if card_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if card_resp.clicked() && !batch_toggled {
        state.selected_recipe_id = Some(meal.id.clone());
        state.pending_cook_recipe = None;
    }
}

fn draw_meal_and_shopping_inspector(ui: &mut egui::Ui, state: &mut AppState) {
    let selected = effective_selected_meal(
        &state.cached_meals,
        state.meal_filter,
        state.selected_recipe_id.as_deref(),
    )
    .cloned();

    if let Some(meal) = selected {
        if let Some(recipe) = state.recipes.iter().find(|r| r.id == meal.id).cloned() {
            studio_card(ui, |ui| {
                ui.label(bold_text(&meal.name, theme::TYPE_DISPLAY, theme::text()));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    pill_badge(
                        ui,
                        &format!(
                            "{} SERVING{}",
                            meal.servings,
                            if meal.servings == 1 { "" } else { "S" }
                        ),
                        theme::info(),
                        theme::info_fill(),
                    );
                    pill_badge(
                        ui,
                        &format!(
                            "STOCK COST {}",
                            meal.estimate_cents
                                .map(money)
                                .unwrap_or_else(|| "UNKNOWN".into())
                        ),
                        theme::accent_bright(),
                        theme::accent_soft(),
                    );
                });

                if !meal.available {
                    ui.label(
                        RichText::new(
                            "Missing grocery prices stay unknown until a real purchase is reviewed.",
                        )
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                    );
                }
                if !meal.soon_expiring.is_empty() {
                    ui.label(semibold_text(
                        format!("Uses soon: {}", meal.soon_expiring.join(", ")),
                        theme::TYPE_META,
                        theme::warn(),
                    ));
                }
                if meal.expiry_unknown {
                    ui.label(
                        RichText::new("Includes stock lots without a recorded expiry date.")
                            .size(theme::TYPE_MICRO)
                            .color(theme::muted()),
                    );
                }

                hairline_divider(ui);
                section_heading(ui, "Ingredients");
                ui.add_space(4.0);
                for ingredient in &meal.ingredients {
                    let covered = ingredient.missing_quantity == "0";
                    ui.horizontal(|ui| {
                        pill_badge(
                            ui,
                            if covered { "ON HAND" } else { "MISSING" },
                            if covered {
                                theme::success()
                            } else {
                                theme::warn()
                            },
                            if covered {
                                theme::success_fill()
                            } else {
                                theme::warn_fill()
                            },
                        );
                        ui.label(semibold_text(
                            &ingredient.name,
                            theme::TYPE_BODY,
                            theme::text(),
                        ));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(mono_num(
                                format!("{} {}", ingredient.required_quantity, ingredient.unit),
                                theme::TYPE_META,
                                theme::muted(),
                            ));
                        });
                    });
                    if !covered {
                        ui.label(
                            RichText::new(format!(
                                "Have {} {} · need {} {}",
                                ingredient.stock_used_quantity,
                                ingredient.unit,
                                ingredient.missing_quantity,
                                ingredient.unit
                            ))
                            .size(theme::TYPE_MICRO)
                            .color(theme::muted()),
                        );
                    }
                }

                if meal.available {
                    hairline_divider(ui);
                    section_heading(ui, "Lots deducted on cook");
                    ui.add_space(2.0);
                    for lot in &meal.consumption {
                        kv_row(
                            ui,
                            &format!("{} ({})", lot.name, lot.zone),
                            format!("{} {}", lot.quantity, lot.unit),
                        );
                    }
                }

                hairline_divider(ui);
                section_heading(ui, "Directions");
                ui.add_space(2.0);
                for (index, step) in meal.steps.iter().enumerate() {
                    ui.label(
                        RichText::new(format!("{}. {}", index + 1, step))
                            .size(theme::TYPE_BODY)
                            .color(theme::text()),
                    );
                }

                ui.add_space(10.0);
                if meal.available {
                    if state.pending_cook_recipe.as_deref() == Some(recipe.id.as_str()) {
                        inset_strip(ui, theme::accent_soft(), |ui| {
                            ui.label(semibold_text(
                                format!("Deduct the listed stock lots for {}?", recipe.name),
                                theme::TYPE_META,
                                theme::text(),
                            ));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if primary_cta(ui, true, "Confirm cook").clicked() {
                                    state.pending_cook_recipe = None;
                                    if let Err(error) =
                                        state.dispatch(AppAction::CookRecipe(recipe.clone()))
                                    {
                                        state.message = error;
                                    }
                                }
                                if secondary_button(ui, true, "Cancel").clicked() {
                                    state.pending_cook_recipe = None;
                                }
                            });
                        });
                    } else if primary_cta(ui, true, "Cook & update stock").clicked() {
                        state.pending_cook_recipe = Some(recipe.id.clone());
                    }
                } else {
                    // Use cached weekly & monthly budget views (zero per-frame SQLite queries!).
                    let mut over_budget = false;
                    for (label, view_res) in [
                        ("Weekly", &state.cached_weekly_budget),
                        ("Monthly", &state.cached_monthly_budget),
                    ] {
                        if let Ok(view) = view_res {
                            if let Some(remaining) = view.remaining_budget_cents {
                                kv_row(ui, &format!("{label} budget left"), money(remaining));
                                over_budget |= remaining <= 0;
                            }
                        }
                    }
                    if over_budget {
                        ui.label(semibold_text(
                            "Budget threshold reached — review Spending before purchasing.",
                            theme::TYPE_META,
                            theme::warn(),
                        ));
                    }
                    ui.add_space(6.0);
                    if primary_cta(ui, true, "+ Add missing to shopping list").clicked() {
                        if let Err(error) = state.dispatch(AppAction::AddMissingToShopping(recipe))
                        {
                            state.message = error;
                        }
                    }
                }
            });
        }
    } else {
        studio_card(ui, |ui| {
            section_heading(ui, "Recipe inspector");
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Select any recipe card to inspect ingredients, stock deductions, and steps.",
                )
                .size(theme::TYPE_META)
                .color(theme::muted()),
            );
        });
    }

    // Persistent Local Shopping List with manual item entry & safe Clear all.
    ui.add_space(12.0);
    let shopping = state.snapshot.shopping.clone();
    studio_card(ui, |ui| {
        ui.horizontal(|ui| {
            section_heading(ui, "Shopping list");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill_badge(
                    ui,
                    &plural(shopping.len(), "ITEM", "ITEMS"),
                    theme::accent_bright(),
                    theme::accent_soft(),
                );
            });
        });
        ui.label(
            RichText::new("Stored locally in SQLite. Prices stay unknown until purchased.")
                .size(theme::TYPE_MICRO)
                .color(theme::muted()),
        );
        ui.add_space(6.0);

        // Quick manual item addition
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.add(
                egui::TextEdit::singleline(&mut state.manual_shop_name)
                    .desired_width(118.0)
                    .hint_text("Add item…"),
            );
            ui.add(
                egui::TextEdit::singleline(&mut state.manual_shop_qty)
                    .desired_width(38.0)
                    .hint_text("1"),
            );
            ui.add(
                egui::TextEdit::singleline(&mut state.manual_shop_unit)
                    .desired_width(48.0)
                    .hint_text("each"),
            );
            let can_add = !state.manual_shop_name.trim().is_empty();
            if secondary_button(ui, can_add, "+ Add").clicked() {
                let name = state.manual_shop_name.clone();
                let quantity = state.manual_shop_qty.clone();
                let unit = state.manual_shop_unit.clone();
                if let Err(err) = state.dispatch(AppAction::AddManualShopping {
                    name,
                    quantity,
                    unit,
                }) {
                    state.message = err;
                }
            }
        });

        hairline_divider(ui);

        if shopping.is_empty() {
            ui.label(
                RichText::new(
                    "Shopping list is empty. Add missing ingredients from any planned meal or type an item above.",
                )
                .size(theme::TYPE_META)
                .color(theme::muted()),
            );
        } else {
            for (idx, item) in shopping.iter().enumerate() {
                if idx > 0 {
                    hairline_divider(ui);
                }
                ui.horizontal(|ui| {
                    ui.label(semibold_text(&item.name, theme::TYPE_BODY, theme::text()));
                    ui.label(mono_num(
                        format!("{} {}", item.quantity, item.unit),
                        theme::TYPE_META,
                        theme::accent_bright(),
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary_button(ui, true, "Remove").clicked() {
                            if let Err(error) = state.dispatch(AppAction::RemoveShopping {
                                name: item.name.clone(),
                                unit: item.unit.clone(),
                            }) {
                                state.message = error;
                            }
                        }
                    });
                });
            }

            ui.add_space(6.0);
            if state.confirm_clear_shopping {
                inset_strip(ui, theme::danger_fill(), |ui| {
                    ui.horizontal(|ui| {
                        if danger_button(ui, true, "Confirm clear all").clicked() {
                            if let Err(err) = state.dispatch(AppAction::ClearShopping) {
                                state.message = err;
                            }
                        }
                        if secondary_button(ui, true, "Cancel").clicked() {
                            state.confirm_clear_shopping = false;
                        }
                    });
                });
            } else if secondary_button(ui, true, "Clear shopping list").clicked() {
                state.confirm_clear_shopping = true;
            }
        }
    });
}
