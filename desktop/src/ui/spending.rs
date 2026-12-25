use bevy_egui::egui::{self, RichText};
use hungerstrike_core::{budget_view, set_budget, Period};

use super::{
    kv_row, money, parse_budget_dollars, pill_badge, primary_cta, section_eyebrow, stat_card,
    status_banner, studio_card, subtle_card,
};
use crate::{theme, AppState};

pub(super) fn draw_workspace(ctx: &egui::Context, state: &mut AppState) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::default()
                .fill(theme::bg())
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("spending_main_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    if !state.message.is_empty() {
                        status_banner(ui, &state.message);
                        ui.add_space(10.0);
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

    let desired = egui::vec2(ui.available_width(), 12.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    ui.painter().rect_filled(rect, 6, theme::field());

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
            ui.painter().rect_filled(seg, 3, color);
            cursor += w;
        }
    }

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        for (label, pct, color) in [
            ("Food", (f / total) * 100.0, theme::accent()),
            ("Household", (h / total) * 100.0, theme::info()),
            ("Tax", (t / total) * 100.0, theme::muted()),
        ] {
            ui.horizontal(|ui| {
                ui.label(RichText::new("■").size(11.0).color(color));
                ui.label(
                    RichText::new(format!("{label} {pct:.0}%"))
                        .size(12.0)
                        .color(theme::muted()),
                );
            });
        }
    });
}

fn draw_spending_dashboard(ui: &mut egui::Ui, state: &mut AppState) {
    section_eyebrow(ui, "SPENDING STUDIO  /  LEDGER & BUDGETS");
    ui.heading("Spending overview");
    ui.label(
        RichText::new(
            "Exact cash flow from confirmed receipts, food vs. household allocation, and post-purchase stock cost events.",
        )
        .size(13.0)
        .color(theme::muted()),
    );
    ui.add_space(8.0);

    if state.snapshot.receipt_count == 0 {
        subtle_card(ui, |ui| {
            ui.label(RichText::new("No confirmed purchases yet").strong());
            ui.label(
                RichText::new(
                    "Verify and confirm a receipt in Receipts to start tracking local food spending and budget progress.",
                )
                .size(12.5)
                .color(theme::muted()),
            );
        });
        ui.add_space(8.0);
    }

    // 4-card top KPI strip
    ui.columns(4, |cols| {
        stat_card(
            &mut cols[0],
            "Net Cash Flow",
            money(state.snapshot.cash_flow_cents),
            &format!("{} confirmed receipt(s)", state.snapshot.receipt_count),
            theme::accent(),
            130.0,
        );
        stat_card(
            &mut cols[1],
            "Food Allocation",
            money(state.snapshot.food_spending_cents),
            "Food lines & food refunds",
            theme::success(),
            130.0,
        );
        stat_card(
            &mut cols[2],
            "Active Kitchen Stock",
            money(state.snapshot.remaining_food_cost_cents),
            "Remaining food value on hand",
            theme::info(),
            130.0,
        );
        stat_card(
            &mut cols[3],
            "Discarded Waste",
            money(state.snapshot.discarded_cost_cents),
            &format!("Consumed: {}", money(state.snapshot.consumed_cost_cents)),
            if state.snapshot.discarded_cost_cents > 0 {
                theme::warn()
            } else {
                theme::muted()
            },
            130.0,
        );
    });

    ui.add_space(12.0);
    ui.columns(2, |columns| {
        studio_card(&mut columns[0], |ui| {
            section_eyebrow(ui, "PURCHASE ALLOCATION");
            ui.label(RichText::new("Where receipt cash went").size(17.5).strong());
            ui.add_space(4.0);
            draw_allocation_bar(
                ui,
                state.snapshot.food_spending_cents,
                state.snapshot.household_goods_cents,
                state.snapshot.tax_cents,
            );
            ui.add_space(6.0);
            kv_row(
                ui,
                "Cash paid / refunded",
                money(state.snapshot.cash_flow_cents),
            );
            ui.separator();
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
            ui.add_space(4.0);
            ui.label(
                RichText::new("Breakdown of cash flow above; never double-counted.")
                    .size(11.5)
                    .color(theme::muted()),
            );
        });

        studio_card(&mut columns[1], |ui| {
            section_eyebrow(ui, "STOCK COST EVENTS");
            ui.label(
                RichText::new("Post-purchase stock usage")
                    .size(17.5)
                    .strong(),
            );
            ui.add_space(4.0);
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
            ui.separator();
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
                    .size(11.5)
                    .color(theme::muted()),
                );
            }
            ui.label(
                RichText::new(format!(
                    "Unknown cost events: {} consumed, {} discarded · {} unpriced lot(s)",
                    state.snapshot.unknown_consumption_count,
                    state.snapshot.unknown_discard_count,
                    state.snapshot.unpriced_lot_count
                ))
                .size(11.5)
                .color(theme::muted()),
            );
        });
    });

    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        ui.heading("Weekly & monthly budgets");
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
            egui::ComboBox::from_id_salt("week_start")
                .selected_text(days[state.week_start as usize])
                .show_ui(ui, |ui| {
                    for (index, day) in days.iter().enumerate() {
                        ui.selectable_value(&mut state.week_start, index as u8, *day);
                    }
                });
            ui.label(
                RichText::new("Week starts")
                    .size(12.5)
                    .color(theme::muted()),
            );
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.reference_date)
                    .desired_width(106.0)
                    .hint_text("YYYY-MM-DD"),
            );
            ui.label(
                RichText::new("Period date")
                    .size(12.5)
                    .color(theme::muted()),
            );
        });
    });
    ui.add_space(6.0);

    ui.columns(2, |columns| {
        for (index, (period, label)) in [(Period::Week, "Weekly"), (Period::Month, "Monthly")]
            .into_iter()
            .enumerate()
        {
            studio_card(&mut columns[index], |ui| {
                section_eyebrow(ui, &format!("{} BUDGET PLAN", label.to_ascii_uppercase()));
                ui.label(RichText::new(format!("{label} budget")).size(18.5).strong());

                let (budget_input, budget_text) = if matches!(period, Period::Week) {
                    (&mut state.weekly_budget, &mut state.weekly_budget_text)
                } else {
                    (&mut state.monthly_budget, &mut state.monthly_budget_text)
                };

                ui.horizontal(|ui| {
                    ui.label("Target (USD)");
                    ui.add_sized([116.0, 28.0], egui::TextEdit::singleline(budget_text));
                    if primary_cta(ui, true, "Save budget").clicked() {
                        match parse_budget_dollars(budget_text) {
                            Some(cents) => {
                                let result = state
                                    .store
                                    .lock()
                                    .map_err(|e| e.to_string())
                                    .and_then(|mut store| set_budget(&mut store, period, Some(cents)));
                                state.message = result
                                    .map(|_| {
                                        *budget_input = cents;
                                        *budget_text = money(cents);
                                        format!("{label} budget saved locally.")
                                    })
                                    .unwrap_or_else(|e| e);
                            }
                            None => {
                                state.message =
                                    "Enter a dollar amount from $0.00 to $1,000,000.00 with no more than two decimal places."
                                        .into()
                            }
                        }
                    }
                });

                let result = state
                    .store
                    .lock()
                    .map_err(|e| e.to_string())
                    .and_then(|store| {
                        budget_view(&store, &state.reference_date, period, state.week_start)
                    });

                match result {
                    Ok(view) => {
                        ui.label(
                            RichText::new(format!(
                                "{} → {}  ·  {} receipt(s)",
                                view.start_date, view.end_date, view.receipt_count
                            ))
                            .size(12.0)
                            .color(theme::muted()),
                        );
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
                            ui.add(
                                egui::ProgressBar::new(ratio.clamp(0.0, 1.0))
                                    .desired_width(ui.available_width())
                                    .fill(bar_color)
                                    .text(format!(
                                        "{} / {} ({:.0}%)",
                                        money(view.cash_flow_cents),
                                        money(budget),
                                        ratio * 100.0
                                    )),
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
                        ui.colored_label(theme::danger(), error);
                    }
                }
            });
        }
    });
}
