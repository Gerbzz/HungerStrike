//! Deterministic End-to-End GUI, Keyboard, Layout, OCR & Persistence Smoke Suite.
//!
//! Drives the actual `ui::draw()` egui pipeline, Bevy 3D camera/visual systems,
//! bundled `ocrs` OCR engine, and SQLite persistence across all 5 workspaces,
//! Dark & Light themes, and both 1440x900 and minimum 1000x700 window sizes.

use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::egui::{self, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape};
use hungerstrike_core::{InventoryAction, Period, ReplaceOrReconcile, Store};

use crate::{scene, theme, ui, AppAction, AppState, MealFilter, ReceiptCommit, Tab};

const SAMPLE_RECEIPT: &str = include_str!("../../core/tests/fixtures/receipts/R001-purchase.txt");
const REFUND_RECEIPT: &str = include_str!("../../core/tests/fixtures/receipts/R002-refund.txt");
const CLEAN_PHOTO: &[u8] = include_bytes!("../../tests/images/synthetic-receipt-clean.png");

#[derive(Debug, Clone)]
struct RenderedText {
    text: String,
    rect: Rect,
}

fn collect_texts_from_shape(shape: &Shape, out: &mut Vec<RenderedText>) {
    match shape {
        Shape::Text(text_shape) => {
            let text = text_shape.galley.job.text.clone();
            let rect = text_shape.visual_bounding_rect();
            out.push(RenderedText { text, rect });
        }
        Shape::Vec(shapes) => {
            for inner in shapes {
                collect_texts_from_shape(inner, out);
            }
        }
        _ => {}
    }
}

fn run_frame(
    ctx: &egui::Context,
    state: &mut AppState,
    width: f32,
    height: f32,
    events: Vec<Event>,
) -> Vec<RenderedText> {
    state.scene_dirty = false;
    state.startup_complete = true;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, height))),
        events,
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        ui::draw(ctx, state);
    });
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect_texts_from_shape(&clipped.shape, &mut texts);
    }
    texts
}

fn key_press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn boot_ctx_and_draw(
    ctx: &egui::Context,
    state: &mut AppState,
    width: f32,
    height: f32,
) -> Vec<RenderedText> {
    // Frame 1 initializes bundled fonts & style; frame 2 renders live workspace; frame 3 settles layout.
    let _ = run_frame(ctx, state, width, height, vec![]);
    let _ = run_frame(ctx, state, width, height, vec![]);
    run_frame(ctx, state, width, height, vec![])
}

fn seed_full_state(state: &mut AppState) {
    state.raw_text = SAMPLE_RECEIPT.into();
    state.dispatch(AppAction::ParseReceipt).unwrap();
    if let Some(draft) = state.draft.as_mut() {
        for item in &mut draft.items {
            if item.name == "spinach" {
                item.expiry_date = Some("2026-10-06".into());
            }
            if item.name == "milk 2%" {
                item.expiry_date = Some("2026-10-07".into());
            }
        }
    }
    state.mark_all_reviewed();
    state
        .dispatch(AppAction::Commit(ReceiptCommit::New))
        .unwrap();

    state.raw_text = REFUND_RECEIPT.into();
    state.dispatch(AppAction::ParseReceipt).unwrap();
    state.mark_all_reviewed();
    state
        .dispatch(AppAction::Commit(ReceiptCommit::New))
        .unwrap();

    state
        .dispatch(AppAction::SetBudget {
            period: Period::Week,
            cents: Some(4_000),
        })
        .unwrap();
    state
        .dispatch(AppAction::SetBudget {
            period: Period::Month,
            cents: Some(12_000),
        })
        .unwrap();
}

#[test]
fn e2e_first_run_navigation_modals_and_escape_with_focused_text_edit() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("inventory.sqlite");
    let mut state = AppState::new(Store::open(&db_path).unwrap(), "2026-10-04".into()).unwrap();
    state.data_file_label = db_path.display().to_string();
    let ctx = egui::Context::default();

    // Clean first-run empty state renders onboarding CTAs without irrelevant chrome.
    let texts = boot_ctx_and_draw(&ctx, &mut state, 1440.0, 900.0);
    assert!(texts
        .iter()
        .any(|t| t.text.contains("Your kitchen is ready")));
    assert!(texts.iter().any(|t| t.text.contains("Try sample receipt")));
    assert!(
        !texts
            .iter()
            .any(|t| t.text.contains("Recategorize confirmed lines")),
        "Empty kitchen must hide Recategorize confirmed lines header"
    );

    // Sweep all 5 tabs via keyboard shortcuts 1-5.
    for (key, expected_tab, marker) in [
        (Key::Num2, Tab::Receipt, "Add & verify a receipt"),
        (Key::Num3, Tab::Meals, "Meals from your kitchen"),
        (Key::Num4, Tab::Spending, "Spending & budgets"),
        (Key::Num5, Tab::Data, "Local data & studio settings"),
        (Key::Num1, Tab::Kitchen, "Kitchen"),
    ] {
        let _ = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![key_press(key)]);
        let rendered = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![]);
        assert_eq!(state.tab, expected_tab);
        assert!(
            rendered.iter().any(|t| t.text.contains(marker)),
            "Expected '{marker}' on {expected_tab:?}"
        );
    }

    // Open Shortcuts via F1, then open About, then simulate a focused TextEdit and verify
    // Escape STILL dismisses the modal and surrenders keyboard focus!
    let _ = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![key_press(Key::F1)]);
    assert!(state.show_shortcuts);

    let fake_input_id = egui::Id::new("focused_search_input");
    ctx.memory_mut(|mem| mem.request_focus(fake_input_id));
    // Render one frame with Escape pressed while focus is requested on an input widget.
    let _ = run_frame(
        &ctx,
        &mut state,
        1440.0,
        900.0,
        vec![key_press(Key::Escape)],
    );
    assert!(
        !state.show_shortcuts,
        "Escape must close Shortcuts modal even when an input has focus"
    );
    assert!(
        ctx.memory(|mem| mem.focused().is_none()),
        "Escape must surrender focused widget"
    );

    // About modal also closes cleanly on Escape even with focused input.
    state.show_about = true;
    ctx.memory_mut(|mem| mem.request_focus(fake_input_id));
    let _ = run_frame(
        &ctx,
        &mut state,
        1440.0,
        900.0,
        vec![key_press(Key::Escape)],
    );
    assert!(
        !state.show_about,
        "Escape must close About modal even when an input has focus"
    );

    // Toggle theme via T shortcut -> Light theme must keep dark strong_text_color.
    let _ = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![key_press(Key::T)]);
    let _ = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![]);
    assert!(!state.dark);
    assert_eq!(ctx.style().visuals.strong_text_color(), theme::LIGHT_TEXT);
}

#[test]
fn e2e_ocr_scan_photo_viewer_review_commit_and_sqlite_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("inventory.sqlite");
    let mut state = AppState::new(Store::open(&db_path).unwrap(), "2026-10-12".into()).unwrap();
    let ctx = egui::Context::default();

    // Run real bundled ocrs OCR on synthetic-receipt-clean.png.
    state
        .dispatch(AppAction::StartOcr(CLEAN_PHOTO.to_vec()))
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while state.ocr_running() {
        state.poll_ocr();
        assert!(std::time::Instant::now() < deadline, "OCR timed out");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(state.receipt_preview.is_some());
    assert!(state.show_receipt_photo);
    state.tab = Tab::Receipt;

    // Render Receipts with side-by-side photo viewer at 150% zoom and OCR boxes on/off.
    // Use a tall viewport so the full scrolled Confirm & Save card is rendered for assertions.
    state.receipt_zoom = 1.5;
    state.show_ocr_boxes = true;
    let texts = boot_ctx_and_draw(&ctx, &mut state, 1440.0, 2200.0);
    assert!(texts.iter().any(|t| t.text.contains("Scanned photo")));
    assert!(texts.iter().any(|t| t.text.contains("150%")));
    assert!(texts
        .iter()
        .any(|t| t.text.contains("Confirm & stock kitchen")));
    // Progressive disclosure: brand-new receipt must NOT show "Replace saved receipt".
    assert!(
        !texts
            .iter()
            .any(|t| t.text.contains("Replace saved receipt")),
        "Replace saved receipt must be hidden on brand-new receipts"
    );

    // Replace draft fields with reconciled canonical purchase lines, estimate expiry, check all, commit.
    state.raw_text = SAMPLE_RECEIPT.into();
    state.dispatch(AppAction::ParseReceipt).unwrap();
    state.dispatch(AppAction::EstimateExpiry(Some(1))).unwrap();
    state.mark_all_reviewed();
    state
        .dispatch(AppAction::Commit(ReceiptCommit::New))
        .unwrap();

    assert_eq!(state.message, "Receipt saved and confirmed stock updated.");
    assert!(state.receipt_preview.is_none());
    assert!(state.draft.is_none());

    // Now if we load a draft whose ID matches the saved receipt, "Replace saved receipt" DOES appear.
    state.raw_text = SAMPLE_RECEIPT.into();
    state.dispatch(AppAction::ParseReceipt).unwrap();
    let _ = run_frame(&ctx, &mut state, 1440.0, 2200.0, vec![]);
    let texts_match = run_frame(&ctx, &mut state, 1440.0, 2200.0, vec![]);
    assert!(
        texts_match
            .iter()
            .any(|t| t.text.contains("Replace saved receipt")),
        "Replace saved receipt should appear when draft ID matches saved receipt"
    );
    state.dispatch(AppAction::CancelReceipt).unwrap();

    // Verify zero raw OCR or photo bytes on disk and persistence across SQLite reopen.
    drop(state);
    let raw_db_bytes = std::fs::read(&db_path).unwrap();
    assert!(!raw_db_bytes.windows(4).any(|w| w == b"\x89PNG"));
    let reopened = AppState::new(Store::open(&db_path).unwrap(), "2026-10-12".into()).unwrap();
    assert_eq!(reopened.snapshot.receipt_count, 1);
    assert!(reopened.snapshot.lots.iter().any(|l| l.name == "milk 2%"));
}

#[test]
fn e2e_kitchen_camera_tab_gating_lot_lifecycle_and_recategorization() {
    let mut app = App::new();
    let mut state = AppState::new(Store::open_in_memory().unwrap(), "2026-10-04".into()).unwrap();
    seed_full_state(&mut state);
    app.insert_resource(state);
    app.init_resource::<Time>();
    app.init_resource::<ButtonInput<KeyCode>>();
    app.init_resource::<ButtonInput<MouseButton>>();
    app.add_message::<MouseMotion>();
    app.add_message::<MouseWheel>();
    app.world_mut().spawn((
        Camera3d::default(),
        Transform::from_xyz(4.2, 4.1, 9.2).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    app.add_systems(Update, scene::camera_controls);

    // Hold ArrowLeft while on non-Kitchen tabs -> camera_yaw MUST NOT change!
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowLeft);
    for tab in [Tab::Receipt, Tab::Meals, Tab::Spending, Tab::Data] {
        app.world_mut().resource_mut::<AppState>().tab = tab;
        let before_yaw = app.world().resource::<AppState>().camera_yaw;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(100));
        app.update();
        let after_yaw = app.world().resource::<AppState>().camera_yaw;
        assert_eq!(
            before_yaw, after_yaw,
            "ArrowLeft must not orbit 3D kitchen while on {tab:?}"
        );
    }

    // Switch back to Tab::Kitchen -> ArrowLeft DOES orbit camera!
    app.world_mut().resource_mut::<AppState>().tab = Tab::Kitchen;
    let before_yaw = app.world().resource::<AppState>().camera_yaw;
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    let after_yaw = app.world().resource::<AppState>().camera_yaw;
    assert!(
        after_yaw < before_yaw,
        "ArrowLeft must orbit camera on Kitchen tab"
    );

    // Verify full lot lifecycle + canonical recategorization.
    let mut state = app.world_mut().remove_resource::<AppState>().unwrap();
    let banana_id = state
        .snapshot
        .lots
        .iter()
        .find(|l| l.name == "bananas")
        .unwrap()
        .id
        .clone();
    state
        .dispatch(AppAction::Inventory(InventoryAction::Consume {
            lot_id: banana_id.clone(),
            quantity: "0.25".into(),
        }))
        .unwrap();
    state
        .dispatch(AppAction::Inventory(InventoryAction::Discard {
            lot_id: banana_id.clone(),
            quantity: "0.25".into(),
        }))
        .unwrap();
    state
        .dispatch(AppAction::Inventory(InventoryAction::Move {
            lot_id: banana_id.clone(),
            zone: "pantry".into(),
        }))
        .unwrap();
    state
        .dispatch(AppAction::Inventory(InventoryAction::SetExpiry {
            lot_id: banana_id.clone(),
            expiry_date: Some("2026-10-08".into()),
            estimated: false,
        }))
        .unwrap();
    assert_eq!(
        state
            .snapshot
            .lots
            .iter()
            .find(|l| l.id == banana_id)
            .unwrap()
            .expiry_date
            .as_deref(),
        Some("2026-10-08")
    );
    state
        .dispatch(AppAction::Inventory(InventoryAction::SetExpiry {
            lot_id: banana_id.clone(),
            expiry_date: None,
            estimated: false,
        }))
        .unwrap();
    assert_eq!(
        state
            .snapshot
            .lots
            .iter()
            .find(|l| l.id == banana_id)
            .unwrap()
            .expiry_date,
        None
    );

    // Canonical recategorization of an untouched confirmed line.
    let soap_line = state
        .snapshot
        .receipt_items
        .iter()
        .find(|i| i.category.starts_with("household."))
        .unwrap()
        .line_id
        .clone();
    state
        .dispatch(AppAction::RecategorizeLine {
            line_id: soap_line,
            category: "household.other".into(),
        })
        .unwrap();
    assert_eq!(state.snapshot.category_edits.len(), 1);
}

#[test]
fn e2e_meals_debounced_date_batch_manual_shopping_cook_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("inventory.sqlite");
    let mut state = AppState::new(Store::open(&db_path).unwrap(), "2026-10-04".into()).unwrap();
    seed_full_state(&mut state);
    state.tab = Tab::Meals;

    let ctx = egui::Context::default();
    let _ = boot_ctx_and_draw(&ctx, &mut state, 1440.0, 900.0);

    // Incomplete typing in planning_date_input MUST NOT blank the Meals workspace!
    state.planning_date_input = "2026-10-".into();
    let texts = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![]);
    assert_eq!(state.reference_date, "2026-10-04");
    assert!(
        texts.iter().any(|t| t.text.contains("Cook now")),
        "Meals must stay populated while typing an incomplete date"
    );
    assert!(texts.iter().any(|t| t.text.contains("Use YYYY-MM-DD")));
    state.planning_date_input = "2026-10-04".into();

    // Switch through CookNow, UseSoon, PlanNext and ingredient search cleanly.
    for filter in [
        MealFilter::CookNow,
        MealFilter::UseSoon,
        MealFilter::PlanNext,
    ] {
        state.meal_filter = filter;
        let _ = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![]);
    }
    state.meal_search = "spinach".into();
    let search_texts = run_frame(&ctx, &mut state, 1440.0, 900.0, vec![]);
    assert!(search_texts
        .iter()
        .any(|t| t.text.to_ascii_lowercase().contains("spinach")));
    state.meal_search.clear();

    // Batch-add missing ingredients for two PlanNext recipes + add manual shopping item.
    let plan_recipes: Vec<_> = state
        .recipes
        .iter()
        .filter(|r| r.id == "tomato-pasta" || r.id == "bean-rice-bowl")
        .cloned()
        .collect();
    state
        .dispatch(AppAction::AddMissingBatch(plan_recipes))
        .unwrap();
    assert!(!state.snapshot.shopping.is_empty());

    state
        .dispatch(AppAction::AddManualShopping {
            name: "olive oil".into(),
            quantity: "1".into(),
            unit: "bottle".into(),
        })
        .unwrap();
    assert!(state
        .snapshot
        .shopping
        .iter()
        .any(|s| s.name == "olive oil"));

    // Cook a ready recipe and confirm kitchen stock decremented.
    let ready_recipe = state
        .recipes
        .iter()
        .find(|r| r.id == "egg-spinach-scramble")
        .cloned()
        .unwrap();
    let eggs_before = state
        .snapshot
        .lots
        .iter()
        .find(|l| l.name == "large eggs")
        .unwrap()
        .quantity
        .clone();
    state.dispatch(AppAction::CookRecipe(ready_recipe)).unwrap();
    let eggs_after = state
        .snapshot
        .lots
        .iter()
        .find(|l| l.name == "large eggs")
        .unwrap()
        .quantity
        .clone();
    assert_ne!(eggs_before, eggs_after);

    // Reopen SQLite and verify shopping list & decremented stock survived.
    drop(state);
    let mut reopened = AppState::new(Store::open(&db_path).unwrap(), "2026-10-04".into()).unwrap();
    assert!(reopened
        .snapshot
        .shopping
        .iter()
        .any(|s| s.name == "olive oil"));
    reopened.dispatch(AppAction::ClearShopping).unwrap();
    assert!(reopened.snapshot.shopping.is_empty());
}

#[test]
fn e2e_spending_budgets_settings_persistence_and_backup_undo_gating() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("inventory.sqlite");
    let mut state = AppState::new(Store::open(&db_path).unwrap(), "2026-10-04".into()).unwrap();
    seed_full_state(&mut state);

    // Initially no restore point exists -> Undo must stay disabled.
    assert!(!state.has_restore_point);

    // Persist week_start, reduce_motion, ui_scale, and clear weekly budget back to None.
    state.dispatch(AppAction::SetWeekStart(6)).unwrap();
    state.dispatch(AppAction::SetReduceMotion(true)).unwrap();
    state.dispatch(AppAction::SetUiScale(1.1)).unwrap();
    state
        .dispatch(AppAction::SetBudget {
            period: Period::Week,
            cents: None,
        })
        .unwrap();
    assert!(state
        .cached_weekly_budget
        .as_ref()
        .unwrap()
        .budget_cents
        .is_none());

    // Export backup, replace a fresh store, verify restore point enabled -> undo -> disabled.
    let backup_bytes = state.export_backup_bytes().unwrap();
    drop(state);

    let reopened = AppState::new(Store::open(&db_path).unwrap(), "2026-10-04".into()).unwrap();
    assert_eq!(reopened.week_start, 6);
    assert!(reopened.reduce_motion);
    assert!((reopened.ui_scale - 1.1).abs() < 0.01);
    assert!(reopened
        .cached_weekly_budget
        .as_ref()
        .unwrap()
        .budget_cents
        .is_none());

    let mut target = AppState::new(Store::open_in_memory().unwrap(), "2026-10-04".into()).unwrap();
    assert!(!target.has_restore_point);
    target
        .dispatch(AppAction::PreviewBackup(backup_bytes))
        .unwrap();
    target
        .dispatch(AppAction::ApplyBackup(ReplaceOrReconcile::Replace))
        .unwrap();
    assert_eq!(target.message, "Backup imported successfully.");
    assert!(target.has_restore_point);
    assert_eq!(target.snapshot.receipt_count, 2);

    // Select a confirmed line for recategorization, then Undo replacement -> stale line ID MUST be pruned!
    let chosen_line = target.snapshot.receipt_items[0].line_id.clone();
    target.recategorize_line_id = Some(chosen_line);
    target.recategorize_value = "food.other".into();

    target.dispatch(AppAction::UndoBackup).unwrap();
    assert!(!target.has_restore_point);
    assert_eq!(target.snapshot.receipt_count, 0);
    assert!(
        target.recategorize_line_id.is_none(),
        "AppState::refresh() must prune stale recategorize_line_id after undo/replace"
    );
    assert!(target.recategorize_value.is_empty());

    // Even if a stale recategorize_line_id were injected directly, Kitchen must not render Apply category.
    target.recategorize_line_id = Some("deleted-line-id".into());
    target.recategorize_value = "food.other".into();
    let ctx = egui::Context::default();
    let texts = boot_ctx_and_draw(&ctx, &mut target, 1440.0, 900.0);
    assert!(!texts.iter().any(|t| t.text == "Apply category"));
}

#[test]
fn e2e_multi_theme_min_viewport_layout_glyph_and_order_regression_gate() {
    let banned_glyphs = [
        '\u{27F2}', // ⟲
        '\u{27F3}', // ⟳
        '\u{25CF}', // ●
        '\u{25A0}', // ■
        '\u{2022}', // •
        '\u{2192}', // →
        '\u{2264}', // ≤
        '\u{FFFD}', // replacement character
    ];
    let banned_debug_tokens = [
        "Receipt: Accepted",
        "Receipt: Duplicate",
        "Receipt: Corrected",
        "Backup: Imported",
        "Backup: Duplicate",
        "confirmed_review",
        "reviewed_receipt",
    ];

    for dark in [true, false] {
        for (width, height) in [(1440.0_f32, 900.0_f32), (1000.0_f32, 700.0_f32)] {
            let mut state =
                AppState::new(Store::open_in_memory().unwrap(), "2026-10-04".into()).unwrap();
            seed_full_state(&mut state);
            state.data_file_label =
                r"C:\Users\Neil's Room\AppData\Local\HungerStrike\inventory.sqlite".into();
            state.dark = dark;
            state.theme_pref = if dark {
                theme::ThemePref::Dark
            } else {
                theme::ThemePref::Light
            };
            state.zone = "fridge".into();
            state.message =
                "SYNTHETIC TEST DATA — application-rendered verification capture".into();
            if let Some(first) = state.snapshot.lots.first() {
                state.lot_id = first.id.clone();
            }

            let ctx = egui::Context::default();
            let _ = boot_ctx_and_draw(&ctx, &mut state, width, height);

            // Sweep every workspace tab + About + Shortcuts modals.
            for tab in [
                Tab::Kitchen,
                Tab::Receipt,
                Tab::Meals,
                Tab::Spending,
                Tab::Data,
            ] {
                state.tab = tab;
                state.show_about = false;
                state.show_shortcuts = false;
                if tab == Tab::Receipt {
                    state.raw_text = SAMPLE_RECEIPT.into();
                    state.dispatch(AppAction::ParseReceipt).unwrap();
                } else {
                    state.draft = None;
                }
                let _ = run_frame(&ctx, &mut state, width, height, vec![]);
                let texts = run_frame(&ctx, &mut state, width, height, vec![]);

                // 1. Assert zero missing/banned Unicode icon glyphs & zero leaked Debug tokens.
                for item in &texts {
                    for ch in banned_glyphs {
                        assert!(
                            !item.text.contains(ch),
                            "Banned glyph {ch:?} found in {:?} (dark={dark}, {width}x{height}): {:?}",
                            tab,
                            item.text
                        );
                    }
                    for token in banned_debug_tokens {
                        assert!(
                            !item.text.contains(token),
                            "Leaked debug token '{token}' found in {:?}: {:?}",
                            tab,
                            item.text
                        );
                    }
                    assert!(
                        !item.text.contains("(s)") && !item.text.contains("(S)"),
                        "Mechanical '(s)' pluralization found in {:?}: {:?}",
                        tab,
                        item.text
                    );
                }

                // 2. Top header non-overlap check at every resolution (including 1000x700!).
                let data_tab_rect = texts
                    .iter()
                    .find(|t| t.rect.top() < 50.0 && t.text.contains("5 Data"))
                    .map(|t| t.rect)
                    .expect("5 Data tab visible in header");
                let about_btn_rect = texts
                    .iter()
                    .find(|t| t.rect.top() < 50.0 && t.text == "About")
                    .map(|t| t.rect)
                    .expect("About button visible in header");
                assert!(
                    data_tab_rect.right() + 6.0 < about_btn_rect.left(),
                    "Header overlap on {:?} ({width}x{height}): '5 Data' right={} vs 'About' left={}",
                    tab,
                    data_tab_rect.right(),
                    about_btn_rect.left()
                );

                // 3. Theme segmented picker strict LTR order ("Dark" < "Light" < "System").
                if width >= 1200.0 {
                    let hdr_dark = texts
                        .iter()
                        .find(|t| t.rect.top() < 50.0 && t.text == "Dark")
                        .map(|t| t.rect.center().x)
                        .expect("Dark button in header");
                    let hdr_light = texts
                        .iter()
                        .find(|t| t.rect.top() < 50.0 && t.text == "Light")
                        .map(|t| t.rect.center().x)
                        .expect("Light button in header");
                    let hdr_sys = texts
                        .iter()
                        .find(|t| t.rect.top() < 50.0 && t.text == "System")
                        .map(|t| t.rect.center().x)
                        .expect("System button in header");
                    assert!(
                        hdr_dark < hdr_light && hdr_light < hdr_sys,
                        "Header theme picker reversed ({width}x{height}): Dark={hdr_dark}, Light={hdr_light}, System={hdr_sys}"
                    );
                }

                // 4. Kitchen-specific layout checks: single-row bottom toolbar & HUD bounds.
                if tab == Tab::Kitchen {
                    let toolbar_buttons: Vec<f32> = texts
                        .iter()
                        .filter(|t| {
                            t.rect.top() > height - 60.0
                                && matches!(
                                    t.text.as_str(),
                                    "Orbit L" | "Orbit R" | "In" | "Out" | "Reset"
                                )
                        })
                        .map(|t| t.rect.center().y)
                        .collect();
                    assert_eq!(
                        toolbar_buttons.len(),
                        5,
                        "All 5 bottom 3D toolbar buttons must render ({width}x{height})"
                    );
                    let min_y = toolbar_buttons
                        .iter()
                        .copied()
                        .fold(f32::INFINITY, f32::min);
                    let max_y = toolbar_buttons
                        .iter()
                        .copied()
                        .fold(f32::NEG_INFINITY, f32::max);
                    assert!(
                        (max_y - min_y) < 4.0,
                        "Bottom 3D toolbar wrapped onto 2 rows ({width}x{height}): y range {min_y}..{max_y}"
                    );

                    // Bottom toolbar left badge/hint must never overlap the Orbit L button.
                    let orbit_l_left = texts
                        .iter()
                        .find(|t| t.rect.top() > height - 60.0 && t.text == "Orbit L")
                        .map(|t| t.rect.left() - 24.0) // account for icon + button padding
                        .expect("Orbit L button");
                    for item in texts
                        .iter()
                        .filter(|t| t.rect.top() > height - 60.0 && t.text == "3D VIEWPORT")
                    {
                        assert!(
                            item.rect.right() + 6.0 < orbit_l_left,
                            "3D VIEWPORT pill overlaps Orbit L ({width}x{height}): pill right={} vs Orbit L left={}",
                            item.rect.right(),
                            orbit_l_left
                        );
                    }

                    // Zone move button "Freezer" in right inspector must stay single-line even at 1000x700.
                    if let Some(freezer_btn) = texts
                        .iter()
                        .find(|t| t.rect.left() > width * 0.6 && t.text == "Freezer")
                    {
                        assert!(
                            freezer_btn.rect.height() < 22.0,
                            "Freezer move button wrapped onto 2 lines ({width}x{height}): height={}",
                            freezer_btn.rect.height()
                        );
                    }

                    // Floating HUD ("Refrigerator") must stay strictly to the left of right inspector!
                    let hud_title = texts
                        .iter()
                        .find(|t| t.text == "Refrigerator")
                        .map(|t| t.rect)
                        .expect("Floating 3D HUD title visible");
                    let right_inspector_text = texts
                        .iter()
                        .find(|t| t.text == "Use first")
                        .map(|t| t.rect)
                        .expect("Right inspector 'Use first' visible");
                    assert!(
                        hud_title.right() + 8.0 < right_inspector_text.left(),
                        "3D HUD overlaps right inspector ({width}x{height}): HUD right={} vs inspector left={}",
                        hud_title.right(),
                        right_inspector_text.left()
                    );
                }

                // 5. Spending at 1440x900: both 'Full period breakdown' headers fit cleanly above y=880.
                if tab == Tab::Spending && width >= 1400.0 && height >= 900.0 {
                    let breakdowns: Vec<_> = texts
                        .iter()
                        .filter(|t| t.text == "Full period breakdown")
                        .collect();
                    assert_eq!(
                        breakdowns.len(),
                        2,
                        "Both Weekly and Monthly 'Full period breakdown' headers must be visible at 1440x900"
                    );
                    for header in breakdowns {
                        assert!(
                            header.rect.bottom() < 880.0,
                            "Spending 'Full period breakdown' clipped near bottom edge: bottom={}",
                            header.rect.bottom()
                        );
                    }
                }

                // 6. Data Studio: verify theme picker LTR order & human-readable audit copy.
                if tab == Tab::Data {
                    let body_dark = texts
                        .iter()
                        .find(|t| t.rect.top() > 80.0 && t.text == "Dark")
                        .map(|t| t.rect.center().x)
                        .expect("Dark button in Data tab");
                    let body_light = texts
                        .iter()
                        .find(|t| t.rect.top() > 80.0 && t.text == "Light")
                        .map(|t| t.rect.center().x)
                        .expect("Light button in Data tab");
                    let body_sys = texts
                        .iter()
                        .find(|t| t.rect.top() > 80.0 && t.text == "System")
                        .map(|t| t.rect.center().x)
                        .expect("System button in Data tab");
                    assert!(body_dark < body_light && body_light < body_sys);
                    assert!(texts.iter().any(|t| t.text.contains("Confirmed receipt")));
                }
            }

            // Also verify About & Shortcuts modals settle, are centered horizontally, and emit zero banned glyphs.
            state.tab = Tab::Kitchen;
            state.show_about = true;
            state.show_shortcuts = false;
            let _ = run_frame(&ctx, &mut state, width, height, vec![]);
            let about_texts = run_frame(&ctx, &mut state, width, height, vec![]);
            assert!(about_texts.iter().any(|t| t.text.contains("Source Sans 3")));
            let about_title = about_texts
                .iter()
                .find(|t| t.text == "About HungerStrike")
                .expect("About modal title");
            assert!(
                (about_title.rect.center().x - width * 0.5).abs() < 80.0,
                "About modal must be centered ({width}x{height}): title center x={}",
                about_title.rect.center().x
            );

            state.show_about = false;
            state.show_shortcuts = true;
            let _ = run_frame(&ctx, &mut state, width, height, vec![]);
            let shortcuts_texts = run_frame(&ctx, &mut state, width, height, vec![]);
            assert!(shortcuts_texts
                .iter()
                .any(|t| t.text.contains("Workspace navigation")));
            let shortcuts_title = shortcuts_texts
                .iter()
                .find(|t| t.text == "Keyboard Shortcuts & Controls")
                .expect("Shortcuts modal title");
            assert!(
                (shortcuts_title.rect.center().x - width * 0.5).abs() < 80.0,
                "Shortcuts modal must be centered ({width}x{height}): title center x={}",
                shortcuts_title.rect.center().x
            );
        }
    }
}
