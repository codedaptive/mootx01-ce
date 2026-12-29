// codechi:test zit
use locus_kit::fact_extractor_model_store::FactExtractorModelRow;

fn row(active: bool) -> FactExtractorModelRow {
    FactExtractorModelRow::new(
        "recipe".into(), "provider".into(), "model".into(), "revision".into(),
        "schema".into(), "closure".into(), 16384, 16, active,
    )
}

fn bitmap_row(state_bitmap: i64) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: "recipe".into(), provider_id: "provider".into(), model_id: "model".into(),
        model_version: "r1".into(), schema_version: "schema".into(), extractor_kind: "closure".into(),
        maximum_input_characters: 16384, maximum_facts_per_source: 16, state_bitmap,
    }
}

#[test]
fn new_active_row_preserves_every_argument() {
    let row = row(true);
    assert_eq!(row.recipe_id, "recipe");
    assert_eq!(row.provider_id, "provider");
    assert_eq!(row.model_id, "model");
    assert_eq!(row.model_version, "revision");
    assert_eq!(row.schema_version, "schema");
    assert_eq!(row.extractor_kind, "closure");
    assert_eq!(row.maximum_input_characters, 16384);
    assert_eq!(row.maximum_facts_per_source, 16);
    assert!(row.is_active());
}

#[test]
fn active_flag_and_boolean_constructors() {
    assert_eq!(FactExtractorModelRow::ACTIVE_FLAG, 1);
    let inactive = row(false);
    assert_eq!(inactive.state_bitmap, 0);
    assert!(!inactive.is_active());
    let active = row(true);
    assert_eq!(active.state_bitmap, 1);
    assert!(active.is_active());
}

#[test]
fn bitmap_controls_active() {
    let cases: [(i64, bool); 8] = [
        (0, false), (1, true), (2, false), (3, true), (4, false), (5, true),
        (0x7FFF_FFFF_FFFF_FFFE, false), (0x7FFF_FFFF_FFFF_FFFF, true),
    ];
    for (bitmap, expected) in cases {
        let row = bitmap_row(bitmap);
        assert_eq!(row.state_bitmap, bitmap, "bitmap {bitmap:#x}");
        assert_eq!(row.is_active(), expected, "bitmap {bitmap:#x}");
    }
}

#[test]
fn equality_includes_all_bitmap_bits() {
    assert_eq!(bitmap_row(3), bitmap_row(3));
    assert_ne!(bitmap_row(3), bitmap_row(1));
    assert_ne!(bitmap_row(2), bitmap_row(0));
}
