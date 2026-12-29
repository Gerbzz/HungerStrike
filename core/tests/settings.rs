use hungerstrike_core::{
    add_manual_shopping_item, clear_shopping_list, confirm_receipt, has_restore_point, parse_text,
    reduce_motion, review, saved_receipt_ids, set_reduce_motion, set_ui_scale, set_ui_theme,
    set_week_start, snapshot, ui_scale, ui_theme, week_start, Store,
};

#[test]
fn theme_setting_defaults_to_unset_and_persists_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("inventory.sqlite");
    {
        let mut store = Store::open(&path).unwrap();
        assert_eq!(ui_theme(&store).unwrap(), None);
        set_ui_theme(&mut store, "dark").unwrap();
    }
    {
        let mut store = Store::open(&path).unwrap();
        assert_eq!(ui_theme(&store).unwrap().as_deref(), Some("dark"));
        // Other writes keep the setting.
        let receipt = std::fs::read_to_string(format!(
            "{}/tests/fixtures/receipts/R001-purchase.txt",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        confirm_receipt(&mut store, review(parse_text(&receipt)).unwrap()).unwrap();
        set_ui_theme(&mut store, "system").unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(ui_theme(&store).unwrap().as_deref(), Some("system"));
}

#[test]
fn unknown_theme_is_rejected_without_changing_the_setting() {
    let mut store = Store::open_in_memory().unwrap();
    set_ui_theme(&mut store, "light").unwrap();
    assert!(set_ui_theme(&mut store, "sepia").is_err());
    assert_eq!(ui_theme(&store).unwrap().as_deref(), Some("light"));
}

#[test]
fn week_start_reduce_motion_and_ui_scale_persist_and_validate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("inventory.sqlite");
    {
        let mut store = Store::open(&path).unwrap();
        assert_eq!(week_start(&store).unwrap(), 0);
        assert!(!reduce_motion(&store).unwrap());
        assert!((ui_scale(&store).unwrap() - 1.0).abs() < f32::EPSILON);
        assert!(!has_restore_point(&store).unwrap());
        assert!(saved_receipt_ids(&store).unwrap().is_empty());

        assert!(set_week_start(&mut store, 7).is_err());
        set_week_start(&mut store, 6).unwrap();
        set_reduce_motion(&mut store, true).unwrap();
        assert!(set_ui_scale(&mut store, 2.0).is_err());
        assert!(set_ui_scale(&mut store, f32::NAN).is_err());
        set_ui_scale(&mut store, 1.1).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(week_start(&store).unwrap(), 6);
    assert!(reduce_motion(&store).unwrap());
    assert!((ui_scale(&store).unwrap() - 1.1).abs() < 0.001);
}

#[test]
fn manual_shopping_items_merge_compatible_units_and_clear_cleanly() {
    let mut store = Store::open_in_memory().unwrap();
    assert!(add_manual_shopping_item(&mut store, "", "1", "each").is_err());
    assert!(add_manual_shopping_item(&mut store, "olive oil", "0", "bottle").is_err());
    add_manual_shopping_item(&mut store, "olive oil", "1", "bottle").unwrap();
    add_manual_shopping_item(&mut store, "Olive Oil", "2", "bottle").unwrap();
    let snap = snapshot(&store).unwrap();
    assert_eq!(snap.shopping.len(), 1);
    assert_eq!(snap.shopping[0].quantity, "3");
    clear_shopping_list(&mut store).unwrap();
    assert!(snapshot(&store).unwrap().shopping.is_empty());
}
