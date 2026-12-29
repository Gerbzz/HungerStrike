#![cfg_attr(
    all(target_os = "windows", not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]

mod brand_icon;
#[cfg(test)]
mod e2e_smoke;
mod ocr;
mod platform;
mod review_hints;
mod scene;
mod theme;
mod ui;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use hungerstrike_core::{
    add_manual_shopping_item, add_recipe_missing_to_shopping, add_recipes_missing_to_shopping,
    apply_import, budget_view, clear_shopping_list, confirm_receipt, confirm_separate_purchase,
    cook_recipe, correct_receipt, estimate_expiry, export_backup, has_restore_point,
    matching_source_receipt, parse_text, parse_user_date, preview_import, recategorize_item,
    record_inventory_action, reduce_motion, remove_shopping_item, restore_last_import, review,
    saved_receipt_ids, set_budget, set_reduce_motion, set_ui_scale, set_ui_theme, set_week_start,
    snapshot, suggest_meals, ui_scale, ui_theme, week_start, AppSnapshot, ApplyOutcome, BudgetView,
    ConfirmOutcome, ImportPreview, InventoryAction, MealSuggestion, Period, ReceiptDraft, Recipe,
    RecipeCollection, ReplaceOrReconcile, Store,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::JoinHandle,
};

pub const DEFAULT_CAMERA_YAW: f32 = 0.36;
pub const DEFAULT_CAMERA_PITCH: f32 = 0.39;
pub const DEFAULT_CAMERA_DISTANCE: f32 = 8.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tab {
    Kitchen,
    Receipt,
    Meals,
    Spending,
    Data,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MealFilter {
    CookNow,
    UseSoon,
    PlanNext,
}

#[derive(Clone, Copy)]
pub(crate) enum ReceiptCommit {
    New,
    Separate,
    Correct,
}

pub(crate) enum AppAction {
    Navigate(Tab),
    SelectZone(String),
    SelectLot(String),
    Inventory(InventoryAction),
    RecategorizeLine {
        line_id: String,
        category: String,
    },
    CookRecipe(Recipe),
    AddMissingToShopping(Recipe),
    AddMissingBatch(Vec<Recipe>),
    AddManualShopping {
        name: String,
        quantity: String,
        unit: String,
    },
    RemoveShopping {
        name: String,
        unit: String,
    },
    ClearShopping,
    ParseReceipt,
    LoadSampleReceipt,
    StartOcr(Vec<u8>),
    /// Estimate expiry for one draft line (`Some(index)`) or all undated lines.
    EstimateExpiry(Option<usize>),
    Commit(ReceiptCommit),
    CancelReceipt,
    SetBudget {
        period: Period,
        cents: Option<i64>,
    },
    SetWeekStart(u8),
    PreviewBackup(Vec<u8>),
    ApplyBackup(ReplaceOrReconcile),
    UndoBackup,
    SetTheme(theme::ThemePref),
    SetReduceMotion(bool),
    SetUiScale(f32),
}

struct OcrTask {
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<Result<ocr::OcrScanOutput, ocr::OcrError>>,
}

#[derive(Resource)]
pub(crate) struct AppState {
    pub store: Mutex<Store>,
    pub snapshot: AppSnapshot,
    pub tab: Tab,
    pub draft: Option<ReceiptDraft>,
    pub raw_text: String,
    pub message: String,
    pub zone: String,
    pub lot_id: String,
    pub quantity: String,
    pub expiry_text: String,
    pub stock_search: String,
    pub meal_search: String,
    /// Set for the isolated synthetic capture routes; shows a persistent label.
    pub synthetic_banner: bool,
    /// Saved theme choice (PWDS Strike Dark Studio by default).
    pub theme_pref: theme::ThemePref,
    /// Operating-system preference reported by the window system, if any.
    pub system_dark: Option<bool>,
    /// Theme in effect this frame.
    pub dark: bool,
    /// Theme the egui style was last built for.
    pub applied_dark: Option<bool>,
    /// Reduce continuous 3D camera & door easing.
    pub reduce_motion: bool,
    /// Saved UI scale factor (0.90..=1.25).
    pub ui_scale: f32,
    pub applied_ui_scale: Option<f32>,
    /// Selected confirmed line for category editing in Kitchen.
    pub recategorize_line_id: Option<String>,
    pub recategorize_value: String,
    /// Inline confirmation guardrails for destructive stock actions.
    pub pending_discard_lot: Option<String>,
    pub pending_cook_recipe: Option<String>,
    /// Validated planning/period date (`YYYY-MM-DD`).
    pub reference_date: String,
    /// Live text buffer for planning/period date so incomplete typing never blanks views.
    pub planning_date_input: String,
    pub week_start: u8,
    pub weekly_budget: i64,
    pub monthly_budget: i64,
    pub weekly_budget_text: String,
    pub monthly_budget_text: String,
    /// Cached derived views (recomputed on snapshot/date/week_start changes, never per-frame).
    pub recipes: Vec<Recipe>,
    pub cached_meals: Vec<MealSuggestion>,
    pub cached_weekly_budget: Result<BudgetView, String>,
    pub cached_monthly_budget: Result<BudgetView, String>,
    pub saved_receipt_ids: HashSet<String>,
    pub has_restore_point: bool,
    /// Inline manual shopping-list entry fields.
    pub manual_shop_name: String,
    pub manual_shop_qty: String,
    pub manual_shop_unit: String,
    pub confirm_clear_shopping: bool,
    pub backup_bytes: Option<Vec<u8>>,
    pub backup_preview: Option<ImportPreview>,
    pub source_match: Option<(String, String)>,
    pub separate_ack: bool,
    ocr_task: Option<OcrTask>,
    /// Transient decoded receipt photo + detected OCR bounding boxes.
    /// Held strictly in RAM while reviewing a scanned receipt and cleared on confirm/discard.
    pub receipt_preview: Option<ocr::OcrPreviewImage>,
    pub receipt_texture: Option<bevy_egui::egui::TextureHandle>,
    pub receipt_zoom: f32,
    pub show_ocr_boxes: bool,
    pub show_receipt_photo: bool,
    pub style_ready: bool,
    pub startup_complete: bool,
    pub show_about: bool,
    pub show_shortcuts: bool,
    pub meal_filter: MealFilter,
    pub selected_recipe_id: Option<String>,
    pub batch_recipe_ids: HashSet<String>,
    pub hold_launch_for_capture: bool,
    pub dormouse_logo: Option<bevy_egui::egui::TextureHandle>,
    pub pwds_logo: Option<bevy_egui::egui::TextureHandle>,
    pub pwds_orange_logo: Option<bevy_egui::egui::TextureHandle>,
    pub data_file_label: String,
    pub scene_dirty: bool,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub camera_distance: f32,
    pub egui_using_pointer: bool,
    pub egui_wants_keyboard: bool,
}

impl AppState {
    fn new(store: Store, today: String) -> Result<Self, String> {
        let snapshot = snapshot(&store)?;
        let theme_pref = theme::ThemePref::parse(ui_theme(&store)?.as_deref());
        let saved_week_start = week_start(&store)?;
        let saved_reduce_motion = reduce_motion(&store)?;
        let saved_ui_scale = ui_scale(&store)?;
        let saved_ids: HashSet<String> = saved_receipt_ids(&store)?.into_iter().collect();
        let restore_available = has_restore_point(&store)?;
        let cached_weekly_budget = budget_view(&store, &today, Period::Week, saved_week_start);
        let cached_monthly_budget = budget_view(&store, &today, Period::Month, saved_week_start);
        let weekly_budget = cached_weekly_budget
            .as_ref()
            .ok()
            .and_then(|view| view.budget_cents)
            .unwrap_or(0);
        let monthly_budget = cached_monthly_budget
            .as_ref()
            .ok()
            .and_then(|view| view.budget_cents)
            .unwrap_or(0);
        let recipes =
            serde_json::from_str::<RecipeCollection>(include_str!("../../assets/recipes.json"))
                .map_err(|e| e.to_string())?
                .recipes;
        let cached_meals = suggest_meals(&snapshot, &recipes, &today).unwrap_or_default();
        let weekly_budget_text = cached_weekly_budget
            .as_ref()
            .ok()
            .and_then(|v| v.budget_cents)
            .map(ui::money)
            .unwrap_or_default();
        let monthly_budget_text = cached_monthly_budget
            .as_ref()
            .ok()
            .and_then(|v| v.budget_cents)
            .map(ui::money)
            .unwrap_or_default();
        Ok(Self {
            store: Mutex::new(store),
            snapshot,
            tab: Tab::Kitchen,
            draft: None,
            raw_text: String::new(),
            message: String::new(),
            zone: "all".into(),
            lot_id: String::new(),
            quantity: "1".into(),
            expiry_text: String::new(),
            stock_search: String::new(),
            meal_search: String::new(),
            synthetic_banner: false,
            theme_pref,
            system_dark: None,
            dark: theme::resolve_dark(theme_pref, None),
            applied_dark: None,
            reduce_motion: saved_reduce_motion,
            ui_scale: saved_ui_scale,
            applied_ui_scale: None,
            recategorize_line_id: None,
            recategorize_value: String::new(),
            pending_discard_lot: None,
            pending_cook_recipe: None,
            planning_date_input: today.clone(),
            reference_date: today,
            week_start: saved_week_start,
            weekly_budget,
            monthly_budget,
            weekly_budget_text,
            monthly_budget_text,
            recipes,
            cached_meals,
            cached_weekly_budget,
            cached_monthly_budget,
            saved_receipt_ids: saved_ids,
            has_restore_point: restore_available,
            manual_shop_name: String::new(),
            manual_shop_qty: "1".into(),
            manual_shop_unit: "each".into(),
            confirm_clear_shopping: false,
            backup_bytes: None,
            backup_preview: None,
            source_match: None,
            separate_ack: false,
            ocr_task: None,
            receipt_preview: None,
            receipt_texture: None,
            receipt_zoom: 1.0,
            show_ocr_boxes: true,
            show_receipt_photo: true,
            style_ready: false,
            startup_complete: false,
            show_about: false,
            show_shortcuts: false,
            meal_filter: MealFilter::CookNow,
            selected_recipe_id: None,
            batch_recipe_ids: HashSet::new(),
            hold_launch_for_capture: false,
            dormouse_logo: None,
            pwds_logo: None,
            pwds_orange_logo: None,
            data_file_label: String::new(),
            scene_dirty: true,
            camera_yaw: DEFAULT_CAMERA_YAW,
            camera_pitch: DEFAULT_CAMERA_PITCH,
            camera_distance: DEFAULT_CAMERA_DISTANCE,
            egui_using_pointer: false,
            egui_wants_keyboard: false,
        })
    }

    pub fn ocr_running(&self) -> bool {
        self.ocr_task.is_some()
    }

    pub fn reset_camera(&mut self) {
        self.camera_yaw = DEFAULT_CAMERA_YAW;
        self.camera_pitch = DEFAULT_CAMERA_PITCH;
        self.camera_distance = DEFAULT_CAMERA_DISTANCE;
    }

    /// Recompute cached meal suggestions & budget views when `reference_date` or `week_start` changes.
    pub fn recompute_derived_views(&mut self) {
        self.cached_meals =
            suggest_meals(&self.snapshot, &self.recipes, &self.reference_date).unwrap_or_default();
        if let Ok(store) = self.store.lock() {
            self.cached_weekly_budget =
                budget_view(&store, &self.reference_date, Period::Week, self.week_start);
            self.cached_monthly_budget =
                budget_view(&store, &self.reference_date, Period::Month, self.week_start);
        }
    }

    /// Validate and commit `planning_date_input` to `reference_date` without blanking views mid-keystroke.
    pub fn sync_planning_date_input(&mut self) -> bool {
        let trimmed = self.planning_date_input.trim();
        if chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").is_ok() {
            if self.reference_date != trimmed {
                self.reference_date = trimmed.to_string();
                self.recompute_derived_views();
            }
            true
        } else {
            false
        }
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        {
            let store = self.store.lock().map_err(|e| e.to_string())?;
            self.snapshot = snapshot(&store)?;
            self.saved_receipt_ids = saved_receipt_ids(&store)?.into_iter().collect();
            self.has_restore_point = has_restore_point(&store)?;
            self.cached_weekly_budget =
                budget_view(&store, &self.reference_date, Period::Week, self.week_start);
            self.cached_monthly_budget =
                budget_view(&store, &self.reference_date, Period::Month, self.week_start);
        }
        if !self.lot_id.is_empty() {
            if let Some(lot) = self.snapshot.lots.iter().find(|lot| lot.id == self.lot_id) {
                self.zone = lot.zone.clone();
            } else {
                self.lot_id.clear();
            }
        }
        if let Some(ref line_id) = self.recategorize_line_id {
            if let Some(item) = self
                .snapshot
                .receipt_items
                .iter()
                .find(|item| &item.line_id == line_id)
            {
                self.recategorize_value = item.category.clone();
            } else {
                self.recategorize_line_id = None;
                self.recategorize_value.clear();
            }
        }
        self.pending_discard_lot = None;
        self.pending_cook_recipe = None;
        self.confirm_clear_shopping = false;
        self.cached_meals =
            suggest_meals(&self.snapshot, &self.recipes, &self.reference_date).unwrap_or_default();
        if let Ok(view) = &self.cached_weekly_budget {
            self.weekly_budget = view.budget_cents.unwrap_or(0);
            self.weekly_budget_text = view.budget_cents.map(ui::money).unwrap_or_default();
        }
        if let Ok(view) = &self.cached_monthly_budget {
            self.monthly_budget = view.budget_cents.unwrap_or(0);
            self.monthly_budget_text = view.budget_cents.map(ui::money).unwrap_or_default();
        }
        self.scene_dirty = true;
        Ok(())
    }

    pub fn export_backup_bytes(&self) -> Result<Vec<u8>, String> {
        let store = self.store.lock().map_err(|e| e.to_string())?;
        export_backup(&store)?.to_bytes()
    }

    fn clear_receipt(&mut self) {
        if let Some(task) = self.ocr_task.take() {
            task.cancel.store(true, Ordering::Relaxed);
        }
        self.draft = None;
        self.raw_text.clear();
        self.source_match = None;
        self.separate_ack = false;
        self.receipt_preview = None;
        self.receipt_texture = None;
        self.receipt_zoom = 1.0;
    }

    fn set_draft_from_text(&mut self, text: String) -> Result<(), String> {
        let draft = parse_text(&text);
        self.source_match = {
            let store = self.store.lock().map_err(|e| e.to_string())?;
            matching_source_receipt(&store, &draft.source_sha256)?
        };
        self.raw_text = text;
        self.draft = Some(draft);
        self.separate_ack = false;
        Ok(())
    }

    /// Recompute the theme in effect from the saved choice and the OS.
    pub fn update_theme(&mut self) {
        let dark = theme::resolve_dark(self.theme_pref, self.system_dark);
        if dark != self.dark {
            self.dark = dark;
            self.scene_dirty = true;
        }
    }

    /// Mark every purchase line in the draft as checked. Used ONLY by isolated
    /// synthetic capture routes and unit tests; the UI requires per-line review.
    fn mark_all_reviewed(&mut self) {
        if let Some(draft) = self.draft.as_mut() {
            for item in &mut draft.items {
                item.reviewed = true;
            }
        }
    }

    /// Fill a clearly flagged expiry estimate for one draft line, or for every
    /// food line that has no date yet. Never overwrites a date a person typed.
    fn estimate_draft_expiry(&mut self, index: Option<usize>) -> Result<usize, String> {
        let draft = self.draft.as_mut().ok_or("no receipt to review")?;
        let purchase_date = draft
            .purchase_date
            .clone()
            .filter(|date| parse_user_date(date).is_ok())
            .ok_or("enter the purchase date first; estimates count from it")?;
        let mut filled = 0;
        for (at, item) in draft.items.iter_mut().enumerate() {
            if index.is_some_and(|wanted| wanted != at) {
                continue;
            }
            if index.is_none() && item.expiry_date.is_some() {
                continue;
            }
            if let Some(estimate) =
                estimate_expiry(&item.name, &item.category, None, &purchase_date)
            {
                item.expiry_date = Some(estimate.date);
                item.expiry_estimated = true;
                filled += 1;
            }
        }
        Ok(filled)
    }

    pub fn poll_ocr(&mut self) {
        if !self
            .ocr_task
            .as_ref()
            .is_some_and(|task| task.handle.is_finished())
        {
            return;
        }
        let task = self.ocr_task.take().expect("finished OCR task");
        match task.handle.join() {
            Ok(Ok(output)) => {
                self.receipt_texture = None;
                self.receipt_preview = Some(output.preview);
                self.show_receipt_photo = true;
                self.message = self
                    .set_draft_from_text(output.text)
                    .map(|_| {
                        "OCR draft ready. Compare every line side-by-side against the photo before confirming."
                            .into()
                    })
                    .unwrap_or_else(|e| {
                        self.receipt_preview = None;
                        e
                    });
            }
            Ok(Err(error)) => {
                self.receipt_preview = None;
                self.receipt_texture = None;
                self.message = format!("{error}. Paste or type the receipt instead.");
            }
            Err(_) => {
                self.receipt_preview = None;
                self.receipt_texture = None;
                self.message =
                    "Offline OCR stopped unexpectedly. Paste or type the receipt instead.".into();
            }
        }
    }

    pub fn dispatch(&mut self, action: AppAction) -> Result<(), String> {
        match action {
            AppAction::Navigate(tab) => {
                self.tab = tab;
                self.pending_discard_lot = None;
                self.pending_cook_recipe = None;
                self.confirm_clear_shopping = false;
            }
            AppAction::SelectZone(zone) => {
                if !["all", "fridge", "freezer", "pantry"].contains(&zone.as_str()) {
                    return Err("unknown kitchen zone".into());
                }
                self.zone = zone;
                self.tab = Tab::Kitchen;
                self.lot_id.clear();
                self.pending_discard_lot = None;
                self.scene_dirty = true;
            }
            AppAction::SelectLot(id) => {
                let lot = self
                    .snapshot
                    .lots
                    .iter()
                    .find(|lot| lot.id == id)
                    .ok_or("stock lot not found")?;
                self.zone = lot.zone.clone();
                self.expiry_text = lot.expiry_date.clone().unwrap_or_default();
                self.lot_id = id;
                self.quantity = "1".into();
                self.pending_discard_lot = None;
                self.tab = Tab::Kitchen;
                self.scene_dirty = true;
            }
            AppAction::Inventory(action) => {
                let verb = match &action {
                    InventoryAction::Consume { .. } => "Stock consumption recorded.",
                    InventoryAction::Discard { .. } => "Discarded stock logged.",
                    InventoryAction::Move { .. } => "Item moved to new storage zone.",
                    InventoryAction::SetExpiry {
                        expiry_date: Some(_),
                        ..
                    } => "Expiry date updated.",
                    InventoryAction::SetExpiry {
                        expiry_date: None, ..
                    } => "Expiry date cleared.",
                };
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    record_inventory_action(&mut store, action)?;
                }
                self.refresh()?;
                self.message = verb.into();
            }
            AppAction::RecategorizeLine { line_id, category } => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    recategorize_item(&mut store, &line_id, &category)?;
                }
                self.refresh()?;
                self.message = "Category updated and recorded in the audit trail.".into();
            }
            AppAction::CookRecipe(recipe) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    cook_recipe(&mut store, &recipe, &self.reference_date)?;
                }
                self.refresh()?;
                self.message = format!("Cooked {}. Confirmed stock was updated.", recipe.name);
            }
            AppAction::AddMissingToShopping(recipe) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    add_recipe_missing_to_shopping(&mut store, &recipe, &self.reference_date)?;
                }
                self.refresh()?;
                self.message = format!(
                    "Missing ingredients for {} added to your local shopping list.",
                    recipe.name
                );
            }
            AppAction::AddMissingBatch(recipes) => {
                let before = self.snapshot.shopping.clone();
                let shopping = {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    add_recipes_missing_to_shopping(&mut store, &recipes, &self.reference_date)?
                };
                self.refresh()?;
                self.meal_filter = MealFilter::PlanNext;
                self.selected_recipe_id = None;
                self.message = if shopping == before {
                    "Shopping list unchanged; any missing groceries are already listed.".into()
                } else {
                    format!(
                        "Combined grocery needs for {} selected meals saved. Larger existing shopping quantities were retained.",
                        recipes.len()
                    )
                };
            }
            AppAction::AddManualShopping {
                name,
                quantity,
                unit,
            } => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    add_manual_shopping_item(&mut store, &name, &quantity, &unit)?;
                }
                self.refresh()?;
                self.manual_shop_name.clear();
                self.manual_shop_qty = "1".into();
                self.message = format!("Added {} to your local shopping list.", name.trim());
            }
            AppAction::RemoveShopping { name, unit } => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    remove_shopping_item(&mut store, &name, &unit)?;
                }
                self.refresh()?;
                self.message = "Shopping item removed.".into();
            }
            AppAction::ClearShopping => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    clear_shopping_list(&mut store)?;
                }
                self.refresh()?;
                self.message = "Shopping list cleared.".into();
            }
            AppAction::ParseReceipt => {
                // Typing/pasting raw text supersedes any prior scanned photo preview.
                self.receipt_preview = None;
                self.receipt_texture = None;
                self.set_draft_from_text(self.raw_text.clone())?;
                self.message = "Review every field, including the date and uncertain lines.".into();
            }
            AppAction::LoadSampleReceipt => {
                self.receipt_preview = None;
                self.receipt_texture = None;
                let sample = include_str!("../../core/tests/fixtures/receipts/R001-purchase.txt")
                    .to_string();
                self.set_draft_from_text(sample)?;
                self.tab = Tab::Receipt;
                self.message =
                    "Sample receipt loaded as a draft. Tick each line after reviewing before saving."
                        .into();
            }
            AppAction::StartOcr(bytes) => {
                if self.ocr_task.is_some() {
                    return Err(
                        "OCR is already running; cancel it before starting another image".into(),
                    );
                }
                let cancel = Arc::new(AtomicBool::new(false));
                let thread_cancel = cancel.clone();
                let handle = std::thread::spawn(move || {
                    ocr::extract_scan_with_cancel(&bytes, &thread_cancel)
                });
                self.ocr_task = Some(OcrTask { cancel, handle });
                self.message = "Reading the photo on this computer. You can cancel.".into();
            }
            AppAction::EstimateExpiry(index) => {
                let filled = self.estimate_draft_expiry(index)?;
                self.message = if filled == 0 {
                    "No estimate available; the expiry stays unknown until you enter it.".into()
                } else {
                    format!(
                        "Estimated expiry added to {} {}. Estimates are labelled; check the package.",
                        filled,
                        if filled == 1 { "line" } else { "lines" }
                    )
                };
            }
            AppAction::Commit(mode) => {
                let draft = self.draft.clone().ok_or("no receipt to confirm")?;
                if matches!(mode, ReceiptCommit::Separate) && !self.separate_ack {
                    return Err("acknowledge that this is a separate purchase first".into());
                }
                let unchecked = draft.items.iter().filter(|item| !item.reviewed).count();
                if unchecked > 0 {
                    return Err(format!(
                        "check every line before confirming ({unchecked} not checked yet)"
                    ));
                }
                let reviewed = review(draft).map_err(|e| e.to_string())?;
                let outcome = {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    match mode {
                        ReceiptCommit::New => confirm_receipt(&mut store, reviewed),
                        ReceiptCommit::Separate => confirm_separate_purchase(&mut store, reviewed),
                        ReceiptCommit::Correct => correct_receipt(&mut store, reviewed),
                    }
                }?;
                self.refresh()?;
                self.clear_receipt();
                self.message = match outcome {
                    ConfirmOutcome::Accepted => "Receipt saved and confirmed stock updated.".into(),
                    ConfirmOutcome::Duplicate => {
                        "Duplicate receipt detected — already saved with no changes.".into()
                    }
                    ConfirmOutcome::Corrected => {
                        "Saved receipt updated and audit trail recorded.".into()
                    }
                };
            }
            AppAction::CancelReceipt => {
                self.clear_receipt();
                self.message = "Temporary receipt review and OCR cleared.".into();
            }
            AppAction::SetBudget { period, cents } => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    set_budget(&mut store, period, cents)?;
                }
                self.refresh()?;
                let label = match period {
                    Period::Week => "Weekly",
                    Period::Month => "Monthly",
                };
                self.message = match cents {
                    Some(_) => format!("{label} budget saved locally."),
                    None => format!("{label} budget target cleared."),
                };
            }
            AppAction::SetWeekStart(day) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    set_week_start(&mut store, day)?;
                }
                self.week_start = day;
                self.recompute_derived_views();
                self.message = "Budget week start saved.".into();
            }
            AppAction::PreviewBackup(bytes) => {
                let preview = {
                    let store = self.store.lock().map_err(|e| e.to_string())?;
                    preview_import(&store, &bytes)?
                };
                self.backup_bytes = Some(bytes);
                self.backup_preview = Some(preview);
                self.message = "Backup preview loaded; review before applying.".into();
            }
            AppAction::ApplyBackup(mode) => {
                let bytes = self
                    .backup_bytes
                    .as_deref()
                    .ok_or("open a backup preview first")?;
                let result = {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    apply_import(&mut store, bytes, mode)?
                };
                self.refresh()?;
                self.backup_bytes = None;
                self.backup_preview = None;
                self.message = match result {
                    ApplyOutcome::Imported => "Backup imported successfully.".into(),
                    ApplyOutcome::Duplicate => {
                        "Backup already matches your current local data.".into()
                    }
                };
            }
            AppAction::SetTheme(pref) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    set_ui_theme(&mut store, pref.as_str())?;
                }
                self.theme_pref = pref;
                self.update_theme();
                self.message = format!("Theme set to {}.", pref.label());
            }
            AppAction::SetReduceMotion(enabled) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    set_reduce_motion(&mut store, enabled)?;
                }
                self.reduce_motion = enabled;
                self.message = if enabled {
                    "Reduced motion enabled for 3D transitions.".into()
                } else {
                    "Smooth 3D motion restored.".into()
                };
            }
            AppAction::SetUiScale(scale) => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    set_ui_scale(&mut store, scale)?;
                }
                self.ui_scale = scale;
                self.message = format!("Interface scale set to {:.0}%.", scale * 100.0);
            }
            AppAction::UndoBackup => {
                {
                    let mut store = self.store.lock().map_err(|e| e.to_string())?;
                    restore_last_import(&mut store)?;
                }
                self.refresh()?;
                self.message = "Previous data restored from local snapshot.".into();
            }
        }
        Ok(())
    }
}

/// Resolve the runtime `assets/` directory from an explicit override, an
/// `assets/` folder beside the executable (portable/release layout), or the
/// workspace checkout when launched directly via Cargo.
fn resolve_assets_dir(
    override_dir: Option<PathBuf>,
    exe_path: Option<&Path>,
    cwd: Option<&Path>,
) -> PathBuf {
    if let Some(dir) = override_dir {
        return dir;
    }
    if let Some(exe_dir) = exe_path.and_then(Path::parent) {
        let adjacent = exe_dir.join("assets");
        if adjacent.join("recipes.json").is_file() || adjacent.is_dir() {
            return adjacent;
        }
        let mut cursor = Some(exe_dir);
        for _ in 0..4 {
            let Some(dir) = cursor else {
                break;
            };
            let candidate = dir.join("assets");
            if candidate.join("recipes.json").is_file() {
                return candidate;
            }
            cursor = dir.parent();
        }
    }
    if let Some(cwd) = cwd {
        let candidate = cwd.join("assets");
        if candidate.join("recipes.json").is_file() {
            return candidate;
        }
    }
    exe_path
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."))
        .join("assets")
}

fn seed_unknown_visual_capture(state: &mut AppState) -> Result<(), String> {
    state.raw_text = include_str!("../../tests/fixtures/visual-unknown-items.txt").into();
    state.dispatch(AppAction::ParseReceipt)?;
    let draft = state.draft.as_mut().ok_or("visual fixture did not parse")?;
    for item in &mut draft.items {
        item.category = match item.name.as_str() {
            "apple juice" => "food.beverage",
            "fresh tomatoes" => "food.produce",
            name => return Err(format!("unexpected visual fixture item: {name}")),
        }
        .into();
        item.uncertainty.retain(|flag| flag != "item unrecognized");
    }
    state.mark_all_reviewed();
    state.dispatch(AppAction::Commit(ReceiptCommit::New))?;
    let juice_id = state
        .snapshot
        .lots
        .iter()
        .find(|lot| lot.name == "apple juice")
        .ok_or("visual fixture juice lot missing")?
        .id
        .clone();
    state.dispatch(AppAction::Inventory(InventoryAction::Move {
        lot_id: juice_id.clone(),
        zone: "fridge".into(),
    }))?;
    state.dispatch(AppAction::SelectZone("fridge".into()))?;
    state.dispatch(AppAction::SelectLot(juice_id))?;
    state.message = "SYNTHETIC TEST DATA - unknown product shapes in isolated local profile".into();
    Ok(())
}

fn main() {
    let path = platform::data_path();
    std::fs::create_dir_all(path.parent().expect("data folder")).expect("create local data folder");
    let migrated_from = match platform::legacy_data_path() {
        Some(legacy) => match platform::migrate_legacy_data(&legacy, &path) {
            Ok(true) => Some(legacy),
            Ok(false) => None,
            Err(error) => {
                rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("HungerStrike could not migrate local data")
                    .set_description(format!(
                        "{error}\n\nThe original kitchen at {} was kept. No new kitchen will be opened. Close any older HungerStrike instance and retry. Destination: {}",
                        legacy.display(), path.display()
                    ))
                    .show();
                std::process::exit(1);
            }
        },
        None => None,
    };
    let (store, recovery) = match Store::open_or_recover(&path) {
        Ok(opened) => opened,
        Err(error) => {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("HungerStrike could not open local data")
                .set_description(format!("{error}\n\nData folder: {}", path.display()))
                .show();
            std::process::exit(1);
        }
    };
    let demo = std::env::var("HUNGERSTRIKE_CAPTURE_DEMO").ok();
    let today = if demo.is_some() {
        "2026-10-04".into()
    } else {
        chrono::Local::now().date_naive().to_string()
    };
    let mut state = AppState::new(store, today).expect("read local inventory");
    state.data_file_label = path.display().to_string();
    if let Some(note) = recovery {
        state.message = format!(
            "Your saved kitchen could not be read ({}), so a fresh one was started. The old file was kept, not deleted, as {} in the HungerStrike data folder.",
            note.reason,
            note.preserved_copy
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
    }
    if let Some(legacy) = migrated_from {
        state.message = format!(
            "Your kitchen was copied from {} to {}. The original files were left where they were.",
            legacy.display(),
            path.display()
        );
    }
    state.hold_launch_for_capture = demo.as_deref() == Some("launch");
    state.synthetic_banner = demo.is_some();
    if let Ok(theme) = std::env::var("HUNGERSTRIKE_CAPTURE_THEME") {
        state.theme_pref = theme::ThemePref::parse(Some(theme.as_str()));
        state.update_theme();
    }
    if demo.as_deref() == Some("receipt-photo") {
        state
            .dispatch(AppAction::StartOcr(
                include_bytes!("../../tests/images/synthetic-receipt-photo.jpg").to_vec(),
            ))
            .expect("start synthetic OCR");
        state
            .dispatch(AppAction::Navigate(Tab::Receipt))
            .expect("show receipt");
    } else if demo.as_deref() == Some("receipt") {
        state.raw_text =
            include_str!("../../core/tests/fixtures/receipts/R001-purchase.txt").into();
        state
            .dispatch(AppAction::ParseReceipt)
            .expect("parse demo receipt");
        state
            .dispatch(AppAction::Navigate(Tab::Receipt))
            .expect("show receipt");
        state.message = "SYNTHETIC TEST DATA — review only; no inventory write".into();
    } else if demo.as_deref() == Some("empty") {
        state.message.clear();
    } else if demo.as_deref() == Some("recovery") {
        state.message = "Your saved kitchen could not be read (file is not a database), so a fresh one was started. The old file was kept, not deleted, as inventory.unreadable-20261004-091500.sqlite in the HungerStrike data folder.".into();
    } else if demo.as_deref() == Some("unknowns") {
        seed_unknown_visual_capture(&mut state).expect("seed synthetic unknown-item capture");
    } else if matches!(
        demo.as_deref(),
        Some(
            "kitchen"
                | "pantry"
                | "freezer"
                | "all"
                | "selected"
                | "meals"
                | "spending"
                | "about"
                | "shortcuts"
                | "plan-next"
                | "plan-added"
                | "cooked"
                | "data"
        )
    ) {
        state.raw_text =
            include_str!("../../core/tests/fixtures/receipts/R001-purchase.txt").into();
        state
            .dispatch(AppAction::ParseReceipt)
            .expect("parse synthetic stock");
        if let Some(draft) = state.draft.as_mut() {
            for item in &mut draft.items {
                if item.name == "spinach" {
                    item.expiry_date = Some("2026-10-06".into());
                }
                if item.name == "milk 2%" {
                    item.expiry_date = Some("2026-10-07".into());
                }
                if item.name == "large eggs" {
                    item.expiry_date = Some("2026-10-24".into());
                    item.expiry_estimated = true;
                }
            }
        }
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .expect("seed synthetic stock");
        state.raw_text = include_str!("../../core/tests/fixtures/receipts/R002-refund.txt").into();
        state
            .dispatch(AppAction::ParseReceipt)
            .expect("parse synthetic second receipt");
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .expect("seed synthetic spending");
        {
            let mut store = state.store.lock().expect("synthetic store lock");
            set_budget(&mut store, Period::Week, Some(4000)).expect("synthetic weekly budget");
            set_budget(&mut store, Period::Month, Some(12000)).expect("synthetic monthly budget");
        }
        state.refresh().expect("refresh synthetic state");
        if matches!(demo.as_deref(), Some("plan-added" | "cooked")) {
            let collection: RecipeCollection =
                serde_json::from_str(include_str!("../../assets/recipes.json"))
                    .expect("read bundled synthetic recipe");
            let id = if demo.as_deref() == Some("plan-added") {
                "tomato-pasta"
            } else {
                "egg-spinach-scramble"
            };
            let recipe = collection
                .recipes
                .into_iter()
                .find(|recipe| recipe.id == id)
                .expect("find bundled synthetic recipe");
            state
                .dispatch(if demo.as_deref() == Some("plan-added") {
                    AppAction::AddMissingToShopping(recipe)
                } else {
                    AppAction::CookRecipe(recipe)
                })
                .expect("apply synthetic recipe action");
        }
        let tab = match demo.as_deref() {
            Some("meals" | "plan-next" | "plan-added") => Tab::Meals,
            Some("spending") => Tab::Spending,
            Some("data") => Tab::Data,
            _ => Tab::Kitchen,
        };
        state
            .dispatch(AppAction::Navigate(tab))
            .expect("show synthetic page");
        if tab == Tab::Kitchen {
            state
                .dispatch(AppAction::SelectZone(
                    match demo.as_deref() {
                        Some("pantry") => "pantry",
                        Some("freezer") => "freezer",
                        Some("all") => "all",
                        _ => "fridge",
                    }
                    .into(),
                ))
                .expect("show synthetic storage");
            if matches!(demo.as_deref(), Some("selected" | "cooked")) {
                if let Some(lot) = state
                    .snapshot
                    .lots
                    .iter()
                    .find(|lot| {
                        lot.zone == "fridge"
                            && (demo.as_deref() != Some("cooked") || lot.name == "large eggs")
                    })
                    .map(|lot| lot.id.clone())
                {
                    state
                        .dispatch(AppAction::SelectLot(lot))
                        .expect("show selected synthetic lot");
                }
            }
        }
        state.message = "SYNTHETIC TEST DATA — application-rendered verification capture".into();
        state.show_about = demo.as_deref() == Some("about");
        state.show_shortcuts = demo.as_deref() == Some("shortcuts");
        if matches!(demo.as_deref(), Some("plan-next" | "plan-added")) {
            state.meal_filter = MealFilter::PlanNext;
            state.selected_recipe_id = if demo.as_deref() == Some("plan-added") {
                Some("tomato-pasta".into())
            } else {
                None
            };
        }
    }
    let resolution = std::env::var("HUNGERSTRIKE_CAPTURE_SIZE")
        .ok()
        .and_then(|size| {
            let (width, height) = size.split_once('x')?;
            Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
        })
        .filter(|(width, height)| (1000..=1920).contains(width) && (700..=1200).contains(height))
        .unwrap_or((1440, 900));
    let exe_path = std::env::current_exe().ok();
    let cwd = std::env::current_dir().ok();
    let assets_dir = resolve_assets_dir(
        std::env::var_os("HUNGERSTRIKE_ASSETS_DIR").map(PathBuf::from),
        exe_path.as_deref(),
        cwd.as_deref(),
    );
    platform::start_system_theme_watch();
    App::new()
        .insert_resource(state)
        .add_plugins((
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets_dir.to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "HungerStrike — Local Kitchen Studio".into(),
                        resolution: resolution.into(),
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 1000.0,
                            min_height: 680.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
            EguiPlugin::default(),
            MeshPickingPlugin,
        ))
        .add_observer(scene::lot_clicked)
        .add_systems(Startup, scene::setup)
        .add_systems(Update, brand_icon::apply)
        .add_systems(
            Update,
            (
                sync_system_theme,
                scene::apply_scene_theme,
                scene::camera_controls,
                scene::sync_visuals,
                scene::animate_visuals,
                capture_once,
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, draw_ui)
        .run();
}

/// Track the operating-system theme: bevy records it on the primary window
/// when the window is created and sends a message when it changes.
fn sync_system_theme(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut changes: MessageReader<bevy::window::WindowThemeChanged>,
    mut state: ResMut<AppState>,
) {
    let mut system_dark = state.system_dark;
    if let Some(dark) = platform::portal_system_dark() {
        system_dark = Some(dark);
    } else if system_dark.is_none() {
        if let Some(theme) = windows.iter().next().and_then(|window| window.window_theme) {
            system_dark = Some(theme == bevy::window::WindowTheme::Dark);
        }
    }
    for change in changes.read() {
        system_dark = Some(change.theme == bevy::window::WindowTheme::Dark);
    }
    if system_dark != state.system_dark {
        state.system_dark = system_dark;
        state.update_theme();
    }
}

fn draw_ui(mut contexts: EguiContexts, mut state: ResMut<AppState>) -> Result {
    state.update_theme();
    state.poll_ocr();
    let ctx = contexts.ctx_mut()?;
    ui::draw(ctx, &mut state);
    state.egui_using_pointer = ctx.wants_pointer_input() || ctx.is_pointer_over_area();
    state.egui_wants_keyboard = ctx.wants_keyboard_input();
    Ok(())
}

fn capture_once(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<AppState>,
    mut captured: Local<bool>,
) {
    let delay = std::env::var("HUNGERSTRIKE_CAPTURE_DELAY")
        .ok()
        .and_then(|secs| secs.parse::<f32>().ok())
        .unwrap_or(2.0)
        .clamp(1.0, 60.0);
    if *captured || time.elapsed_secs() < delay || state.ocr_task.is_some() {
        return;
    }
    if let Some(path) = std::env::var_os("HUNGERSTRIKE_CAPTURE_PATH") {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(PathBuf::from(path)))
            .observe(exit_after_capture);
        *captured = true;
    }
}

/// With `HUNGERSTRIKE_CAPTURE_EXIT=1`, close normally after screenshot observers
/// finish (the save observer writes synchronously).
fn exit_after_capture(
    _captured: On<ScreenshotCaptured>,
    windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
    mut close: MessageWriter<bevy::window::WindowCloseRequested>,
) {
    if std::env::var("HUNGERSTRIKE_CAPTURE_EXIT").as_deref() == Ok("1") {
        for window in &windows {
            info!("Capture complete; requesting normal primary-window close");
            close.write(bevy::window::WindowCloseRequested { window });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hungerstrike_core::DraftItem;

    #[test]
    fn capture_exit_uses_normal_window_close_lifecycle() {
        use bevy::window::{ClosingWindow, PrimaryWindow, WindowCloseRequested};

        let mut app = App::new();
        app.add_plugins(WindowPlugin::default());
        app.add_observer(exit_after_capture);
        let window = app
            .world_mut()
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(app.world())
            .unwrap();
        let screenshot = app.world_mut().spawn_empty().id();
        let previous = std::env::var_os("HUNGERSTRIKE_CAPTURE_EXIT");
        let mut disabled_requests = Vec::new();
        for flag in [None, Some("0"), Some("true")] {
            match flag {
                Some(value) => std::env::set_var("HUNGERSTRIKE_CAPTURE_EXIT", value),
                None => std::env::remove_var("HUNGERSTRIKE_CAPTURE_EXIT"),
            }
            app.world_mut().trigger(ScreenshotCaptured {
                entity: screenshot,
                image: Image::default(),
            });
            disabled_requests.push((
                app.world()
                    .resource::<Messages<WindowCloseRequested>>()
                    .len(),
                app.should_exit(),
            ));
        }
        std::env::set_var("HUNGERSTRIKE_CAPTURE_EXIT", "1");
        app.world_mut().trigger(ScreenshotCaptured {
            entity: screenshot,
            image: Image::default(),
        });
        match previous {
            Some(value) => std::env::set_var("HUNGERSTRIKE_CAPTURE_EXIT", value),
            None => std::env::remove_var("HUNGERSTRIKE_CAPTURE_EXIT"),
        }

        assert!(
            disabled_requests
                .iter()
                .all(|(count, exit)| *count == 0 && exit.is_none()),
            "capture without exact exit opt-in must keep the window open"
        );
        let requests = app.world().resource::<Messages<WindowCloseRequested>>();
        assert_eq!(
            requests.len(),
            1,
            "capture must request native window close"
        );
        assert_eq!(
            requests
                .iter_current_update_messages()
                .next()
                .unwrap()
                .window,
            window
        );
        assert!(
            app.should_exit().is_none(),
            "do not exit while the native window is live"
        );
        app.update();
        assert!(app.world().get::<ClosingWindow>(window).is_some());
        assert!(
            app.should_exit().is_none(),
            "allow a render frame to release its window handle"
        );
        app.update();
        assert!(app.world().get_entity(window).is_err());
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    const RECEIPT: &str = include_str!("../../core/tests/fixtures/receipts/R001-purchase.txt");

    #[test]
    fn unknown_visual_fixture_is_corrected_before_isolated_inventory_seed() {
        let raw = include_str!("../../tests/fixtures/visual-unknown-items.txt");
        let draft = parse_text(raw);
        assert_eq!(
            draft
                .items
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>(),
            ["apple juice", "fresh tomatoes"]
        );
        assert!(review(draft).is_err(), "unknown categories need review");

        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-04".into()).unwrap();
        seed_unknown_visual_capture(&mut state).unwrap();
        assert_eq!(state.snapshot.receipt_count, 1);
        assert_eq!(state.snapshot.cash_flow_cents, 728);
        assert_eq!(state.zone, "fridge");
        assert_eq!(state.snapshot.lots.len(), 2);
        assert!(state
            .snapshot
            .lots
            .iter()
            .all(|lot| lot.zone == "fridge" && lot.expiry_date.is_none()));
        assert_eq!(
            state
                .snapshot
                .lots
                .iter()
                .find(|lot| lot.id == state.lot_id)
                .map(|lot| lot.name.as_str()),
            Some("apple juice")
        );
    }

    #[test]
    fn cancel_clears_temporary_ocr_preview_and_review_state() {
        let store = Store::open_in_memory().unwrap();
        let mut state = AppState::new(store, "2026-10-03".into()).unwrap();
        state.raw_text = "VISA ENDING 1234".into();
        state.receipt_preview = Some(ocr::OcrPreviewImage {
            width: 8,
            height: 8,
            rgba: vec![0; 8 * 8 * 4],
            boxes: Vec::new(),
        });
        state.draft = Some(parse_text(
            "DATE 2026-10-03\nMILK 2% 1 GAL 4.29\nSUBTOTAL 4.29\nTAX 0.00\nTOTAL 4.29",
        ));
        state.dispatch(AppAction::CancelReceipt).unwrap();
        assert!(state.raw_text.is_empty());
        assert!(state.draft.is_none());
        assert!(state.receipt_preview.is_none());
        assert_eq!(state.snapshot.receipt_count, 0);
    }

    #[test]
    fn app_actions_cover_zone_picking_list_selection_navigation_and_stock_use() {
        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-03".into()).unwrap();
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        assert_eq!(state.snapshot.receipt_count, 0);
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        let banana = state
            .snapshot
            .lots
            .iter()
            .find(|lot| lot.name == "bananas")
            .unwrap()
            .id
            .clone();
        state.scene_dirty = false;
        state
            .dispatch(AppAction::SelectZone("fridge".into()))
            .unwrap();
        assert_eq!(state.zone, "fridge");
        assert!(state.scene_dirty);
        state
            .dispatch(AppAction::SelectLot(banana.clone()))
            .unwrap();
        assert_eq!(state.lot_id, banana);
        state.dispatch(AppAction::Navigate(Tab::Meals)).unwrap();
        assert_eq!(state.tab, Tab::Meals);
        state
            .dispatch(AppAction::Inventory(InventoryAction::Consume {
                lot_id: banana.clone(),
                quantity: "0.25".into(),
            }))
            .unwrap();
        assert_eq!(
            state
                .snapshot
                .lots
                .iter()
                .find(|lot| lot.id == banana)
                .unwrap()
                .quantity,
            "1"
        );
        state
            .dispatch(AppAction::Inventory(InventoryAction::Move {
                lot_id: banana.clone(),
                zone: "pantry".into(),
            }))
            .unwrap();
        assert_eq!(state.zone, "pantry");
        assert_eq!(state.lot_id, banana);
        assert_eq!(
            state
                .snapshot
                .lots
                .iter()
                .find(|lot| lot.id == banana)
                .unwrap()
                .zone,
            "pantry"
        );
    }

    #[test]
    fn app_actions_keep_receipt_pending_until_confirm_and_cancel_does_not_write() {
        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-03".into()).unwrap();
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        assert!(state.draft.is_some());
        assert_eq!(state.snapshot.receipt_count, 0);
        state.dispatch(AppAction::CancelReceipt).unwrap();
        assert!(state.raw_text.is_empty());
        assert_eq!(state.snapshot.receipt_count, 0);
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        assert_eq!(state.snapshot.receipt_count, 1);
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        assert!(state.source_match.is_some());
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        assert_eq!(state.snapshot.receipt_count, 1);
    }

    #[test]
    fn app_separate_purchase_requires_acknowledgment_and_new_identity() {
        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-03".into()).unwrap();
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        state.raw_text = RECEIPT.into();
        state.dispatch(AppAction::ParseReceipt).unwrap();
        let draft = state.draft.as_mut().unwrap();
        draft.id = "R001-SECOND".into();
        draft.purchase_date = Some("2026-10-04".into());
        for (index, item) in draft.items.iter_mut().enumerate() {
            item.line_id = format!("R001-SECOND-L{:02}", index + 1);
        }
        state.mark_all_reviewed();
        assert!(state
            .dispatch(AppAction::Commit(ReceiptCommit::Separate))
            .is_err());
        assert_eq!(state.snapshot.receipt_count, 1);
        state.separate_ack = true;
        state.mark_all_reviewed();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::Separate))
            .unwrap();
        assert_eq!(state.snapshot.receipt_count, 2);
        assert_eq!(
            state.snapshot.receipt_edits[1].action,
            "separate_purchase_confirmed"
        );
    }

    #[test]
    fn app_backup_preview_replace_and_undo_follow_state_actions() {
        let mut source =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-03".into()).unwrap();
        source.raw_text = RECEIPT.into();
        source.dispatch(AppAction::ParseReceipt).unwrap();
        source.mark_all_reviewed();
        source
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        let backup = source.export_backup_bytes().unwrap();
        let mut target =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-03".into()).unwrap();
        assert!(target
            .dispatch(AppAction::PreviewBackup(b"invalid".to_vec()))
            .is_err());
        assert_eq!(target.snapshot.receipt_count, 0);
        target.dispatch(AppAction::PreviewBackup(backup)).unwrap();
        assert_eq!(target.backup_preview.as_ref().unwrap().incoming_receipts, 1);
        target
            .dispatch(AppAction::ApplyBackup(ReplaceOrReconcile::Replace))
            .unwrap();
        assert_eq!(target.snapshot.receipt_count, 1);
        target.dispatch(AppAction::UndoBackup).unwrap();
        assert_eq!(target.snapshot.receipt_count, 0);
    }

    fn load_photo(state: &mut AppState, bytes: &[u8]) {
        state.dispatch(AppAction::StartOcr(bytes.to_vec())).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while state.ocr_task.is_some() {
            state.poll_ocr();
            assert!(
                std::time::Instant::now() < deadline,
                "OCR worker did not finish"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    fn correct_r101_draft(state: &mut AppState) {
        let draft = state.draft.as_mut().expect("OCR draft");
        draft.id = "R101".into();
        draft.purchase_date = Some("2026-10-12".into());
        let lines = [
            ("bananas", "1.25", "lb", 86, "food.produce"),
            ("milk 2%", "1", "gal", 429, "food.dairy"),
            ("large eggs", "12", "egg", 349, "food.dairy"),
            ("spinach", "5", "oz", 299, "food.produce"),
            ("rice", "2", "lb", 379, "food.pantry"),
        ];
        draft.items = lines
            .iter()
            .enumerate()
            .map(
                |(index, (name, quantity, unit, cents, category))| DraftItem {
                    line_id: format!("R101-L{:02}", index + 1),
                    raw: String::new(),
                    name: (*name).into(),
                    quantity: Some((*quantity).into()),
                    unit: Some((*unit).into()),
                    gross_cents: Some(*cents),
                    discount_cents: 0,
                    net_cents: Some(*cents),
                    category: (*category).into(),
                    expiry_date: None,
                    expiry_estimated: false,
                    uncertainty: Vec::new(),
                    reviewed: false,
                },
            )
            .collect();
        draft.refunds.clear();
        draft.unallocated_adjustments.clear();
        draft.known_subtotal_cents = 1542;
        draft.printed_subtotal_cents = Some(1542);
        draft.printed_tax_cents = Some(0);
        draft.printed_total_cents = Some(1542);
        draft.uncertainty.clear();
    }

    #[test]
    fn bundled_ocr_draft_needs_line_review_and_repeat_photo_is_held_as_duplicate() {
        let photo = include_bytes!("../../tests/images/synthetic-receipt-clean.png");
        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-12".into()).unwrap();
        load_photo(&mut state, photo);
        assert!(
            state.receipt_preview.is_some(),
            "side-by-side preview is retained while reviewing"
        );
        let draft = state.draft.clone().expect("bundled OCR returns a draft");
        assert!(
            draft.items.iter().all(|item| item.expiry_date.is_none()),
            "a receipt never provides expiry dates"
        );
        assert!(state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .is_err());
        assert_eq!(state.snapshot.receipt_count, 0);

        correct_r101_draft(&mut state);
        assert!(review(state.draft.clone().unwrap()).is_ok());
        let error = state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap_err();
        assert!(error.contains("check every line"), "{error}");
        assert_eq!(state.snapshot.receipt_count, 0);
        for index in 0..4 {
            state.draft.as_mut().unwrap().items[index].reviewed = true;
        }
        assert!(state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap_err()
            .contains("1 not checked"));

        state.dispatch(AppAction::EstimateExpiry(Some(1))).unwrap();
        let milk = &state.draft.as_ref().unwrap().items[1];
        assert_eq!(milk.expiry_date.as_deref(), Some("2026-10-19"));
        assert!(milk.expiry_estimated);
        assert!(state.draft.as_ref().unwrap().items[0].expiry_date.is_none());

        state.draft.as_mut().unwrap().items[4].reviewed = true;
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        assert!(
            state.receipt_preview.is_none(),
            "preview image is cleared from memory once confirmed"
        );
        assert_eq!(
            (state.snapshot.receipt_count, state.snapshot.cash_flow_cents),
            (1, 1542)
        );
        let milk = state
            .snapshot
            .lots
            .iter()
            .find(|lot| lot.name == "milk 2%")
            .unwrap();
        assert!(milk.expiry_estimated);

        load_photo(&mut state, photo);
        assert!(state.source_match.is_some());
        correct_r101_draft(&mut state);
        state.mark_all_reviewed();
        let error = state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap_err();
        assert!(error.contains("already imported"), "{error}");
        assert_eq!(
            (state.snapshot.receipt_count, state.snapshot.cash_flow_cents),
            (1, 1542)
        );
        state.dispatch(AppAction::EstimateExpiry(Some(1))).unwrap();
        state
            .dispatch(AppAction::Commit(ReceiptCommit::New))
            .unwrap();
        assert_eq!(
            state.message,
            "Duplicate receipt detected — already saved with no changes."
        );
        assert_eq!(
            (state.snapshot.receipt_count, state.snapshot.cash_flow_cents),
            (1, 1542)
        );
    }

    #[test]
    fn corrupt_photo_and_cancelled_ocr_never_write() {
        let mut state =
            AppState::new(Store::open_in_memory().unwrap(), "2026-10-12".into()).unwrap();
        load_photo(
            &mut state,
            include_bytes!("../../tests/images/synthetic-receipt-truncated.png"),
        );
        assert!(state.draft.is_none());
        assert!(state.receipt_preview.is_none());
        assert!(state.message.contains("not a readable PNG or JPEG"));
        assert_eq!(state.snapshot.receipt_count, 0);

        state
            .dispatch(AppAction::StartOcr(
                include_bytes!("../../tests/images/synthetic-receipt-photo.jpg").to_vec(),
            ))
            .unwrap();
        assert!(
            state.dispatch(AppAction::StartOcr(Vec::new())).is_err(),
            "only one OCR job at a time"
        );
        state.dispatch(AppAction::CancelReceipt).unwrap();
        assert!(state.ocr_task.is_none());
        assert!(state.draft.is_none());
        assert!(state.receipt_preview.is_none());
        assert_eq!(state.snapshot.receipt_count, 0);
    }

    #[test]
    fn batch_feedback_distinguishes_unchanged_and_retained_quantities() {
        let mut store = Store::open_in_memory().unwrap();
        confirm_receipt(&mut store, review(parse_text(RECEIPT)).unwrap()).unwrap();
        let mut state = AppState::new(store, "2026-10-04".into()).unwrap();
        let banana_meal = |id: &str, quantity: &str| Recipe {
            id: id.into(),
            name: id.into(),
            servings: 1,
            ingredients: vec![hungerstrike_core::RecipeIngredient {
                name: "banana".into(),
                quantity: quantity.into(),
                unit: "lb".into(),
            }],
            steps: vec!["Slice the banana.".into()],
        };

        state
            .dispatch(AppAction::AddMissingBatch(vec![banana_meal(
                "covered", "0.25",
            )]))
            .unwrap();
        assert!(state.snapshot.shopping.is_empty());
        assert_eq!(
            state.message,
            "Shopping list unchanged; any missing groceries are already listed."
        );
        assert!(state.meal_filter == MealFilter::PlanNext);

        state
            .dispatch(AppAction::AddMissingBatch(vec![banana_meal(
                "larger", "1.5",
            )]))
            .unwrap();
        assert_eq!(state.snapshot.shopping[0].quantity, "0.25");
        assert!(state.message.contains("saved"));
        assert!(state
            .message
            .contains("Larger existing shopping quantities"));

        state
            .dispatch(AppAction::AddMissingBatch(vec![banana_meal(
                "smaller", "1.4",
            )]))
            .unwrap();
        assert_eq!(state.snapshot.shopping[0].quantity, "0.25");
        assert_eq!(
            state.message,
            "Shopping list unchanged; any missing groceries are already listed."
        );
    }

    #[test]
    fn theme_choice_defaults_to_dark_studio_persists_and_follows_system() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("inventory.sqlite");
        {
            let mut state =
                AppState::new(Store::open(&path).unwrap(), "2026-10-18".into()).unwrap();
            assert_eq!(state.theme_pref, theme::ThemePref::Dark);
            assert!(state.dark, "PWDS Strike Dark Studio is the default");
            state.system_dark = Some(false);
            state.update_theme();
            assert!(state.dark, "Dark ignores a light OS preference");
            state
                .dispatch(AppAction::SetTheme(theme::ThemePref::Light))
                .unwrap();
            assert!(!state.dark, "switching applies without a restart");
            state
                .dispatch(AppAction::SetTheme(theme::ThemePref::System))
                .unwrap();
            assert!(!state.dark, "System follows a light OS");
            state.system_dark = Some(true);
            state.update_theme();
            assert!(state.dark, "System follows a dark OS");
        }
        let reopened = AppState::new(Store::open(&path).unwrap(), "2026-10-18".into()).unwrap();
        assert_eq!(reopened.theme_pref, theme::ThemePref::System);
        assert!(reopened.dark, "no OS report yet: System starts dark");
    }

    #[test]
    fn resolve_assets_dir_prefers_override_then_adjacent_then_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let workspace_assets = dir.path().join("assets");
        std::fs::create_dir_all(&workspace_assets).unwrap();
        std::fs::write(workspace_assets.join("recipes.json"), b"{}").unwrap();
        let exe = dir.path().join("target").join("release").join("app.exe");

        assert_eq!(
            resolve_assets_dir(Some("custom".into()), Some(&exe), None),
            PathBuf::from("custom")
        );
        assert_eq!(resolve_assets_dir(None, Some(&exe), None), workspace_assets);
    }
}
