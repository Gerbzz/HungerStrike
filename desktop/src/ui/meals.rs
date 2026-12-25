use bevy_egui::egui::{self, Color32, RichText};
use hungerstrike_core::{
    budget_view, suggest_meals, MealSuggestion, Period, Recipe, RecipeCollection,
};

use super::{
    kv_row, money, pill_badge, primary_cta, secondary_button, section_eyebrow, status_banner,
    studio_card, subtle_card,
};
use crate::{theme, AppAction, AppState, MealFilter};

fn recipe_suggestions(state: &AppState) -> Result<(Vec<Recipe>, Vec<MealSuggestion>), String> {
    let collection: RecipeCollection =
        serde_json::from_str(include_str!("../../../assets/recipes.json"))
            .map_err(|error| error.to_string())?;
    let suggestions = suggest_meals(&state.snapshot, &collection.recipes, &state.reference_date)?;
    Ok((collection.recipes, suggestions))
}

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
    egui::SidePanel::right("meal_details")
        .resizable(true)
        .default_width(376.0)
        .width_range(320.0..=520.0)
        .frame(
            egui::Frame::default()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0_f32, theme::border()))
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
                .inner_margin(egui::Margin::same(22)),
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
    section_eyebrow(ui, "MEAL STUDIO  /  BUNDLED LOCAL RECIPES");
    ui.horizontal_wrapped(|ui| {
        ui.heading("Meals from your kitchen");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.reference_date)
                    .desired_width(106.0)
                    .hint_text("YYYY-MM-DD"),
            );
            ui.label(
                RichText::new("Planning date")
                    .size(12.5)
                    .color(theme::muted()),
            );
        });
    });
    ui.label(
        RichText::new(
            "Matches 10 original bundled recipes against confirmed fridge, freezer, and pantry stock.",
        )
        .size(13.0)
        .color(theme::muted()),
    );
    ui.add_space(8.0);

    let (recipes, suggestions) = match recipe_suggestions(state) {
        Ok(result) => result,
        Err(error) => {
            status_banner(ui, &error);
            return;
        }
    };

    let cook_count = suggestions.iter().filter(|meal| meal.available).count();
    let soon_count = suggestions
        .iter()
        .filter(|meal| meal.available && !meal.soon_expiring.is_empty())
        .count();
    let plan_count = suggestions.len() - cook_count;

    studio_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (label, filter, count) in [
                ("Cook now", MealFilter::CookNow, cook_count),
                ("Use soon", MealFilter::UseSoon, soon_count),
                ("Plan next", MealFilter::PlanNext, plan_count),
            ] {
                let selected = state.meal_filter == filter;
                let btn = egui::Button::new(
                    RichText::new(format!("{label}  ({count})"))
                        .size(13.5)
                        .strong()
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            theme::text()
                        }),
                )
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
                .corner_radius(7)
                .min_size(egui::vec2(126.0, 32.0));
                if ui.add(btn).clicked() {
                    state.meal_filter = filter;
                    state.selected_recipe_id = None;
                }
            }

            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut state.meal_search)
                    .desired_width((ui.available_width() - 64.0).clamp(140.0, 260.0))
                    .hint_text("Search recipe or ingredient…"),
            );
            if !state.meal_search.is_empty() && secondary_button(ui, true, "Clear").clicked() {
                state.meal_search.clear();
            }
        });

        state
            .batch_recipe_ids
            .retain(|id| recipes.iter().any(|recipe| &recipe.id == id));
        let batch: Vec<_> = recipes
            .iter()
            .filter(|recipe| state.batch_recipe_ids.contains(&recipe.id))
            .cloned()
            .collect();

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if primary_cta(
                ui,
                !batch.is_empty(),
                format!("Add selected meals to shopping list ({})", batch.len()),
            )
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
                RichText::new("Tick meals across tabs to combine missing grocery quantities.")
                    .size(12.0)
                    .color(theme::muted()),
            );
        });
    });

    if state.meal_filter == MealFilter::UseSoon {
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Dates are user-entered planning cues. Always check food condition before cooking.",
            )
            .size(12.0)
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
        subtle_card(ui, |ui| {
            ui.label(
                RichText::new(if !query.is_empty() {
                    "No recipes match your search filter"
                } else {
                    match state.meal_filter {
                        MealFilter::CookNow => "No complete recipe ready from usable stock",
                        MealFilter::UseSoon => "No ready recipe uses stock expiring within 3 days",
                        MealFilter::PlanNext => "Every bundled recipe is already covered by stock!",
                    }
                })
                .strong(),
            );
            if state.meal_filter == MealFilter::CookNow && query.is_empty() {
                ui.label(
                    RichText::new(
                        "Switch to Plan next to inspect recipes ranked by fewest missing ingredients.",
                    )
                    .size(12.5)
                    .color(theme::muted()),
                );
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
        ui.add_space(8.0);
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
        egui::Stroke::new(1.5_f32, theme::accent())
    } else {
        egui::Stroke::new(1.0_f32, theme::border())
    };
    let fill = if selected {
        theme::accent_soft()
    } else {
        theme::surface()
    };

    egui::Frame::default()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&meal.name).size(17.5).strong());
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
                    if secondary_button(
                        ui,
                        true,
                        if selected { "Inspecting" } else { "Inspect" },
                    )
                    .clicked()
                    {
                        state.selected_recipe_id = Some(meal.id.clone());
                    }
                    let mut planned = state.batch_recipe_ids.contains(&meal.id);
                    if ui.checkbox(&mut planned, "Batch").changed() {
                        if planned {
                            state.batch_recipe_ids.insert(meal.id.clone());
                        } else {
                            state.batch_recipe_ids.remove(&meal.id);
                        }
                    }
                });
            });

            ui.add_space(4.0);
            let frac = (meal.stock_coverage_percent as f32 / 100.0).clamp(0.0, 1.0);
            ui.add(
                egui::ProgressBar::new(frac)
                    .desired_width(ui.available_width())
                    .desired_height(6.0)
                    .fill(if meal.available {
                        theme::success()
                    } else {
                        theme::accent()
                    }),
            );
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} serving{}  ·  {have}/{total_ing} ingredients in stock  ·  recorded stock cost {cost}",
                        meal.servings,
                        if meal.servings == 1 { "" } else { "s" },
                    ))
                    .size(12.5)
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
                ui.label(
                    RichText::new(if missing.len() > 3 {
                        format!("Missing: {preview}, +{} more", missing.len() - 3)
                    } else {
                        format!("Missing: {preview}")
                    })
                    .size(12.5)
                    .color(theme::accent_bright()),
                );
            } else if !meal.soon_expiring.is_empty() {
                ui.label(
                    RichText::new(format!("Prioritizes: {}", meal.soon_expiring.join(", ")))
                        .size(12.5)
                        .color(theme::warn()),
                );
            }
        });
}

fn draw_meal_and_shopping_inspector(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "MEALS  /  RECIPE INSPECTOR");

    if let Ok((recipes, suggestions)) = recipe_suggestions(state) {
        let selected = effective_selected_meal(
            &suggestions,
            state.meal_filter,
            state.selected_recipe_id.as_deref(),
        );
        if let Some(meal) = selected {
            if let Some(recipe) = recipes.iter().find(|r| r.id == meal.id).cloned() {
                studio_card(ui, |ui| {
                    ui.heading(meal.name.as_str());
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
                            .size(12.0)
                            .color(theme::muted()),
                        );
                    }
                    if !meal.soon_expiring.is_empty() {
                        ui.colored_label(
                            theme::warn(),
                            format!("Uses soon: {}", meal.soon_expiring.join(", ")),
                        );
                    }
                    if meal.expiry_unknown {
                        ui.label(
                            RichText::new("Includes stock lots without a recorded expiry date.")
                                .size(11.5)
                                .color(theme::muted()),
                        );
                    }

                    ui.separator();
                    section_eyebrow(ui, "INGREDIENTS");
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
                            ui.label(
                                RichText::new(format!(
                                    "{} · {} {}",
                                    ingredient.name, ingredient.required_quantity, ingredient.unit
                                ))
                                .strong(),
                            );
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
                                .size(12.0)
                                .color(theme::muted()),
                            );
                        }
                    }

                    if meal.available {
                        ui.separator();
                        section_eyebrow(ui, "LOTS CONSUMED ON COOK");
                        for lot in &meal.consumption {
                            kv_row(
                                ui,
                                &format!("{} ({})", lot.name, lot.zone),
                                format!("{} {}", lot.quantity, lot.unit),
                            );
                        }
                    }

                    ui.separator();
                    section_eyebrow(ui, "DIRECTIONS");
                    for (index, step) in meal.steps.iter().enumerate() {
                        ui.label(RichText::new(format!("{}. {}", index + 1, step)).size(13.0));
                    }

                    ui.add_space(8.0);
                    if meal.available {
                        if primary_cta(ui, true, "Cook & update confirmed stock").clicked() {
                            if let Err(error) = state.dispatch(AppAction::CookRecipe(recipe)) {
                                state.message = error;
                            }
                        }
                    } else {
                        if let Ok(store) = state.store.lock() {
                            let mut over_budget = false;
                            for (period, label) in
                                [(Period::Week, "Weekly"), (Period::Month, "Monthly")]
                            {
                                if let Ok(view) = budget_view(
                                    &store,
                                    &state.reference_date,
                                    period,
                                    state.week_start,
                                ) {
                                    if let Some(remaining) = view.remaining_budget_cents {
                                        kv_row(
                                            ui,
                                            &format!("{label} budget left"),
                                            money(remaining),
                                        );
                                        over_budget |= remaining <= 0;
                                    }
                                }
                            }
                            if over_budget {
                                ui.colored_label(
                                    theme::warn(),
                                    "Budget threshold reached — review Spending before purchasing.",
                                );
                            }
                        }
                        ui.add_space(4.0);
                        if primary_cta(ui, true, "+ Add missing to shopping list").clicked() {
                            if let Err(error) =
                                state.dispatch(AppAction::AddMissingToShopping(recipe))
                            {
                                state.message = error;
                            }
                        }
                    }
                });
            }
        } else {
            subtle_card(ui, |ui| {
                ui.label(RichText::new("Select a recipe card to view steps").strong());
            });
        }
    }

    // Persistent Local Shopping List (always accessible regardless of active meal filter!)
    ui.add_space(12.0);
    let shopping = state.snapshot.shopping.clone();
    studio_card(ui, |ui| {
        ui.horizontal(|ui| {
            section_eyebrow(ui, "LOCAL SHOPPING LIST");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill_badge(
                    ui,
                    &format!("{} ITEM(S)", shopping.len()),
                    theme::accent_bright(),
                    theme::accent_soft(),
                );
            });
        });
        ui.label(
            RichText::new("Stored locally in SQLite. Prices remain unknown until purchased.")
                .size(11.5)
                .color(theme::muted()),
        );
        ui.add_space(4.0);

        if shopping.is_empty() {
            ui.label(
                RichText::new(
                    "Shopping list is empty. Add missing ingredients from any planned meal.",
                )
                .size(12.5)
                .color(theme::muted()),
            );
        } else {
            for item in shopping {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&item.name).strong());
                    ui.label(
                        RichText::new(format!("{} {}", item.quantity, item.unit))
                            .size(12.5)
                            .color(theme::accent_bright()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary_button(ui, true, "Remove").clicked() {
                            if let Err(error) = state.dispatch(AppAction::RemoveShopping {
                                name: item.name,
                                unit: item.unit,
                            }) {
                                state.message = error;
                            }
                        }
                    });
                });
                ui.separator();
            }
        }
    });
}
