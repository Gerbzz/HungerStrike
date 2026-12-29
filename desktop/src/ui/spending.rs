use bevy_egui::egui::{self, RichText, Stroke};
use hungerstrike_core::Period;

use super::{
    hairline_divider, icons, kv_row, money, mono_num, page_heading, parse_budget_dollars,
    pill_badge, plural, primary_cta, secondary_button, section_heading, semibold_text,
    status_banner, studio_progress_bar,
};
use crate::{theme, AppAction, AppState};

/// Slightly tighter card padding for Spending so all 3 dashboard tiers including
/// 'Full period breakdown' sit cleanly above the fold at 1440x900.
fn spending_card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(theme::surface())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .shadow(theme::card_shadow())
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(16, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::default()
                .fill(theme::bg())
                .inner_margin(egui::Margin::symmetric(22, 12)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("spending_main_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    if !state.message.is_empty() {
                        status_banner(ui, &state.message);
                        ui.add_space(6.0);
                    }
                    draw_spending_dashboard(ui, state);
                });
        });
}

fn draw_allocation_bar(ui: &mut egui::Ui, food: i64, household: i64, tax: i64) {
    let f = food.max(0) as f32;
    let h = household.max(0) as f32;
    let t = tax.max(0) as f32;
    let total = f + h + t;
    if total <= 0.0 {
        return;
    }

    let desired = egui::vec2(ui.available_width(), 10.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    ui.painter().rect_filled(rect, 5.0, theme::field());

    let mut cursor = rect.left();
    for (part, color) in [
        (f / total, theme::accent()),
        (h / total, theme::info()),
        (t / total, theme::muted()),
    ] {
        let w = rect.width() * part;
        if w >= 1.0 {
            let seg = egui::Rect::from_min_max(
                egui::pos2(cursor, rect.top()),
                egui::pos2((cursor + w).min(rect.right()), rect.bottom()),
            );
            ui.painter().rect_filled(seg, 3.0, color);
            cursor += w;
        }
    }

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        for (label, pct, color) in [
            ("Food", (f / total) * 100.0, theme::accent()),
            ("Household", (h / total) * 100.0, theme::info()),
            ("Tax", (t / total) * 100.0, theme::muted()),
        ] {
            ui.horizontal(|ui| {
                icons::legend_swatch(ui, 9.0, color);
                ui.label(
                    RichText::new(format!("{label} "))
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
                ui.label(mono_num(
                    format!("{pct:.0}%"),
                    theme::TYPE_META,
                    theme::text(),
                ));
            });
        }
    });
}

fn draw_spending_dashboard(ui: &mut egui::Ui, state: &mut AppState) {
    page_heading(ui, "Spending & budgets");
    ui.label(
        RichText::new(
            "Exact cash flow from confirmed receipts, food vs. household allocation, and post-purchase stock cost events.",
        )
        .size(theme::TYPE_BODY)
        .color(theme::muted()),
    );
    ui.add_space(6.0);

    if state.snapshot.receipt_count == 0 {
        spending_card(ui, |ui| {
            section_heading(ui, "No confirmed purchases yet");
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Verify and confirm a receipt in Receipts to start tracking local food spending and budget progress.",
                )
                .size(theme::TYPE_META)
                .color(theme::muted()),
            );
        });
        ui.add_space(8.0);
    }

    // Integrated Culinary Ledger Strip (replaces generic 4-card hero-metric grid).
    spending_card(ui, |ui| {
        let receipt_sub = plural(
            state.snapshot.receipt_count,
            "confirmed receipt",
            "confirmed receipts",
        );
        let consumed_sub = format!("Consumed {}", money(state.snapshot.consumed_cost_cents));
        let waste_color = if state.snapshot.discarded_cost_cents > 0 {
            theme::warn()
        } else {
            theme::muted()
        };
        let columns_data = [
            (
                "Net cash flow",
                money(state.snapshot.cash_flow_cents),
                receipt_sub.as_str(),
                theme::accent_bright(),
            ),
            (
                "Food allocation",
                money(state.snapshot.food_spending_cents),
                "Food lines & food refunds",
                theme::success(),
            ),
            (
                "Active kitchen stock",
                money(state.snapshot.remaining_food_cost_cents),
                "Remaining food value on hand",
                theme::info(),
            ),
            (
                "Discarded waste",
                money(state.snapshot.discarded_cost_cents),
                consumed_sub.as_str(),
                waste_color,
            ),
        ];

        ui.columns(4, |cols| {
            for (idx, (label, value, sub, accent)) in columns_data.into_iter().enumerate() {
                let col_ui = &mut cols[idx];
                if idx > 0 {
                    let rect = col_ui.max_rect();
                    col_ui.painter().line_segment(
                        [
                            egui::pos2(rect.left() - 6.0, rect.top() + 2.0),
                            egui::pos2(rect.left() - 6.0, rect.top() + 56.0),
                        ],
                        Stroke::new(1.0_f32, theme::border()),
                    );
                }
                col_ui.spacing_mut().item_spacing.y = 2.0;
                col_ui.label(
                    RichText::new(label)
                        .size(theme::TYPE_META)
                        .color(theme::muted()),
                );
                col_ui.label(mono_num(value, theme::TYPE_KPI, accent));
                col_ui.label(
                    RichText::new(sub)
                        .size(theme::TYPE_MICRO)
                        .color(theme::muted()),
                );
            }
        });
    });

    ui.add_space(8.0);
    ui.columns(2, |columns| {
        spending_card(&mut columns[0], |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            section_heading(ui, "Where receipt cash went");
            draw_allocation_bar(
                ui,
                state.snapshot.food_spending_cents,
                state.snapshot.household_goods_cents,
                state.snapshot.tax_cents,
            );
            kv_row(
                ui,
                "Cash paid / refunded",
                money(state.snapshot.cash_flow_cents),
            );
            hairline_divider(ui);
            kv_row(
                ui,
                "Food lines and refunds",
                money(state.snapshot.food_spending_cents),
            );
            kv_row(
                ui,
                "Household lines and refunds",
                money(state.snapshot.household_goods_cents),
            );
            kv_row(ui, "Sales tax", money(state.snapshot.tax_cents));
            ui.label(
                RichText::new("Breakdown of cash flow above; never double-counted.")
                    .size(theme::TYPE_MICRO)
                    .color(theme::muted()),
            );
        });

        spending_card(&mut columns[1], |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            section_heading(ui, "Post-purchase stock usage");
            kv_row(
                ui,
                "Consumed food cost",
                money(state.snapshot.consumed_cost_cents),
            );
            kv_row(
                ui,
                "Discarded food cost",
                money(state.snapshot.discarded_cost_cents),
            );
            kv_row(
                ui,
                "Remaining food inventory",
                money(state.snapshot.remaining_food_cost_cents),
            );
            hairline_divider(ui);
            kv_row(
                ui,
                "Refund without stock reversal",
                money(state.snapshot.refund_without_stock_reversal_cents),
            );
            if state.snapshot.refund_without_stock_reversal_cents != 0 {
                ui.label(
                    RichText::new(
                        "Refund credited; physical stock retained until consumed or discarded.",
                    )
                    .size(theme::TYPE_MICRO)
                    .color(theme::muted()),
                );
            }
            ui.label(
                RichText::new(format!(
                    "Unknown cost events: {} consumed, {} discarded · {}",
                    state.snapshot.unknown_consumption_count,
                    state.snapshot.unknown_discard_count,
                    plural(
                        state.snapshot.unpriced_lot_count,
                        "unpriced lot",
                        "unpriced lots"
                    )
                ))
                .size(theme::TYPE_MICRO)
                .color(theme::muted()),
            );
        });
    });

    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        section_heading(ui, "Weekly & monthly budgets");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let days = [
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ];
            let mut chosen_day = state.week_start;
            egui::ComboBox::from_id_salt("week_start")
                .selected_text(days[state.week_start as usize])
                .show_ui(ui, |ui| {
                    for (index, day) in days.iter().enumerate() {
                        ui.selectable_value(&mut chosen_day, index as u8, *day);
                    }
                });
            if chosen_day != state.week_start {
                if let Err(err) = state.dispatch(AppAction::SetWeekStart(chosen_day)) {
                    state.message = err;
                }
            }
            ui.label(
                RichText::new("Week starts")
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
            );
            ui.add_space(8.0);
            let date_valid = state.sync_planning_date_input();
            if !date_valid {
                ui.label(
                    RichText::new("YYYY-MM-DD")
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
                RichText::new("Period date")
                    .size(theme::TYPE_META)
                    .color(theme::muted()),
            );
        });
    });
    ui.add_space(4.0);

    let weekly_cached = state.cached_weekly_budget.clone();
    let monthly_cached = state.cached_monthly_budget.clone();
    let mut pending_budget_action: Option<(Period, Option<i64>)> = None;

    ui.columns(2, |columns| {
        for (index, (period, label, cached_view)) in [
            (Period::Week, "Weekly", &weekly_cached),
            (Period::Month, "Monthly", &monthly_cached),
        ]
        .into_iter()
        .enumerate()
        {
            spending_card(&mut columns[index], |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                section_heading(ui, &format!("{label} budget"));

                let budget_text = if matches!(period, Period::Week) {
                    &mut state.weekly_budget_text
                } else {
                    &mut state.monthly_budget_text
                };
                let has_target = cached_view
                    .as_ref()
                    .ok()
                    .and_then(|v| v.budget_cents)
                    .is_some();

                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Target (USD)")
                            .size(theme::TYPE_META)
                            .color(theme::muted()),
                    );
                    ui.add(
                        egui::TextEdit::singleline(budget_text)
                            .desired_width(104.0)
                            .hint_text("$0.00"),
                    );
                    if primary_cta(ui, true, "Save").clicked() {
                        match parse_budget_dollars(budget_text) {
                            Some(cents) => {
                                pending_budget_action = Some((period, Some(cents)));
                            }
                            None => {
                                state.message =
                                    "Enter a dollar amount from $0.00 to $1,000,000.00 with no more than two decimal places."
                                        .into();
                            }
                        }
                    }
                    if secondary_button(ui, has_target, "Clear")
                        .on_hover_text(if has_target {
                            "Remove this budget target"
                        } else {
                            "No budget target is currently set"
                        })
                        .clicked()
                    {
                        pending_budget_action = Some((period, None));
                    }
                });

                match cached_view {
                    Ok(view) => {
                        ui.label(mono_num(
                            format!(
                                "{} to {} · {}",
                                view.start_date,
                                view.end_date,
                                plural(view.receipt_count, "receipt", "receipts")
                            ),
                            theme::TYPE_MICRO,
                            theme::muted(),
                        ));
                        if let Some(budget) = view.budget_cents.filter(|b| *b > 0) {
                            let used = view.cash_flow_cents.max(0);
                            let ratio = used as f32 / budget as f32;
                            let bar_color = if ratio > 1.0 {
                                theme::danger()
                            } else if ratio >= 0.8 {
                                theme::warn()
                            } else {
                                theme::success()
                            };
                            studio_progress_bar(
                                ui,
                                ratio,
                                bar_color,
                                &format!("{} of {}", money(view.cash_flow_cents), money(budget)),
                                &format!("{:.0}%", ratio * 100.0),
                            );
                        } else {
                            pill_badge(ui, "NO TARGET SET", theme::muted(), theme::panel());
                        }
                        kv_row(
                            ui,
                            "Remaining budget",
                            view.remaining_budget_cents
                                .map(money)
                                .unwrap_or_else(|| "not set".into()),
                        );
                        kv_row(ui, "Period cash flow", money(view.cash_flow_cents));

                        egui::CollapsingHeader::new("Full period breakdown")
                            .id_salt(("period_breakdown", label))
                            .default_open(false)
                            .show(ui, |ui| {
                                kv_row(ui, "Food", money(view.food_spending_cents));
                                kv_row(ui, "Household", money(view.household_goods_cents));
                                kv_row(ui, "Tax", money(view.tax_cents));
                                kv_row(ui, "Discounts", money(view.discounts_cents));
                                kv_row(ui, "Refunds", money(view.refunds_cents));
                                kv_row(
                                    ui,
                                    "Unallocated reconciliation",
                                    money(view.reconciliation_cents),
                                );
                            });
                    }
                    Err(error) => {
                        ui.label(semibold_text(error, theme::TYPE_META, theme::danger()));
                    }
                }
            });
        }
    });

    if let Some((period, cents)) = pending_budget_action {
        if let Err(err) = state.dispatch(AppAction::SetBudget { period, cents }) {
            state.message = err;
        }
    }
}
