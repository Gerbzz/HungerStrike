mod backup;
mod budget;
mod expiry;
mod inventory;
mod ledger;
mod migration;
mod model;
mod receipt;
mod recipes;
mod settings;
mod store;

pub use backup::{
    apply_import, export_backup, has_restore_point, preview_import, restore_last_import,
    ApplyOutcome, ImportPreview, PortableBackup, ReplaceOrReconcile,
};
pub use budget::{budget_view, set_budget, BudgetView, Period};
pub use expiry::{estimate_expiry, parse_user_date, ExpiryEstimate};
pub use inventory::record_inventory_action;
pub use ledger::{
    confirm_receipt, confirm_separate_purchase, correct_receipt, matching_source_receipt,
    recategorize_item, saved_receipt_ids, snapshot,
};
pub use model::{
    AppSnapshot, CategoryEdit, ConfirmOutcome, InventoryAction, LotView, ReceiptEdit,
    ReceiptItemView, ShoppingItem,
};
pub use model::{DraftItem, DraftStatus, ReceiptDraft, RefundLine, ReviewError, ReviewedReceipt};
pub use receipt::{parse_text, review};
pub use recipes::{
    add_manual_shopping_item, add_recipe_missing_to_shopping, add_recipes_missing_to_shopping,
    clear_shopping_list, cook_recipe, remove_shopping_item, suggest_meals, LotUse, MealSuggestion,
    Recipe, RecipeCollection, RecipeIngredient,
};
pub use settings::{
    reduce_motion, set_reduce_motion, set_ui_scale, set_ui_theme, set_week_start, ui_scale,
    ui_theme, week_start,
};
pub use store::{RecoveryNote, Store};

pub use migration::migrate_legacy_data;
