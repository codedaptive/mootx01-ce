// codechi:test rit
use crate::*;
use crate::upgrade_declaration::upgrade_declaration;
use locus_kit::schema::{KIT_ID, SCHEMA_VERSION};
use persistence_kit::schema::SchemaOperation;
use persistence_kit::types::{ColumnType, TypedValue};

#[test]
fn ladder_ends_at_declared_version() {
    assert!(upgrade_declaration(SCHEMA_VERSION).ladder_ends_at_declared_version());
}

#[test]
fn kit_id_matches_swift() {
    assert_eq!(KIT_ID, "LocusKit");
}

#[test]
fn schema_version_is_twenty_four_with_debt_index_drop_hop() {
    let m = upgrade_declaration(SCHEMA_VERSION);
    let drop_hop = m.migrations.iter().find(|hop| hop.to_version == 24).unwrap();
    assert_eq!((drop_hop.from_version, drop_hop.to_version), (23, 24));
    assert_eq!(drop_hop.operations.len(), 3);
    for (operation, expected) in drop_hop.operations.iter().zip([
        "idx_drawers_span_debt",
        "idx_kg_facts_vector_debt",
        "idx_kg_facts_vector_holders",
    ]) {
        assert!(matches!(operation, SchemaOperation::DropIndex { name } if name == expected));
    }
}

#[test]
fn schema_version_is_twenty_five_with_snapshot_hlc_hop() {
    assert_eq!(SCHEMA_VERSION, 25);
    assert_eq!(SUPPORTED_UPGRADE_FLOOR, 10);
    let m = upgrade_declaration(SCHEMA_VERSION);
    assert_eq!(m.migrations.len(), 7);
    let snapshot_hop = m.migrations.last().unwrap();
    assert_eq!((snapshot_hop.from_version, snapshot_hop.to_version), (24, 25));
    assert_eq!(snapshot_hop.operations.len(), 3);
    for (operation, name) in snapshot_hop.operations.iter().zip(["physical_time", "logical_count", "node_id"]) {
        assert!(matches!(operation, SchemaOperation::AddColumn { table, column }
            if table == "snapshot_registry" && column.name == name
                && column.column_type == ColumnType::Int && !column.nullable
                && column.default_value == Some(TypedValue::Int(0))), "{operation:?}");
    }
    let marker = &m.migrations[2];
    assert_eq!((marker.from_version, marker.to_version), (20, 21));
    assert!(matches!(&marker.operations[0], SchemaOperation::AddColumn { table, column }
        if table == "kg_facts" && column.name == "derivation_result_id" && column.nullable));
    let mask = &m.migrations[3];
    assert_eq!((mask.from_version, mask.to_version), (21, 22));
    assert!(matches!(&mask.operations[0], SchemaOperation::AddColumn { table, column }
        if table == "kg_facts" && column.name == "template_bitmap" && !column.nullable
            && column.default_value == Some(TypedValue::Bitmap(0))));
    let event_time_hop = &m.migrations[4];
    assert_eq!((event_time_hop.from_version, event_time_hop.to_version), (22, 23));
    assert!(matches!(&event_time_hop.operations[0], SchemaOperation::Custom { sqlite: Some(sql), .. } if sql == EVENT_TIME_REPAIR_SQL));
    assert!(matches!(&event_time_hop.operations[1], SchemaOperation::RebuildTable { name } if name == "drawers"));
    assert!(matches!(&event_time_hop.operations[2], SchemaOperation::AddIndex(index) if index.name == "idx_drawers_eventTime"));
    let drawers = m.tables.iter().find(|t| t.name == "drawers").unwrap();
    let event_time = drawers.columns.iter().find(|c| c.name == "eventTime").expect("eventTime column");
    assert!(!event_time.nullable, "eventTime is NOT NULL since v23");
    let hop = &m.migrations[0];
    assert_eq!((hop.from_version, hop.to_version), (10, 19));
    assert_eq!(hop.operations.len(), 13);
    for op in &hop.operations {
        let touched = match op {
            SchemaOperation::AddColumn { table, column } => format!("{table}.{}", column.name),
            SchemaOperation::CreateTable(decl) => decl.name.clone(),
            SchemaOperation::AddIndex(idx) => idx.name.clone(),
            other => format!("{other:?}"),
        };
        assert!(
            !touched.contains("distilled") && !touched.contains("adornment"),
            "retired object in the v10 → v19 hop: {touched}"
        );
    }
    assert!(matches!(
        &hop.operations[11],
        SchemaOperation::CreateTable(decl) if decl.name == "encoder_models"
    ));
    let facts = &m.migrations[1];
    assert_eq!((facts.from_version, facts.to_version), (19, 20));
    assert_eq!(facts.operations.len(), 13);
    assert!(matches!(
        &facts.operations[12],
        SchemaOperation::CreateTable(decl) if decl.name == "fact_extractor_models"
    ));
    assert!(matches!(
        &hop.operations[12],
        SchemaOperation::AddColumn { table, column } if table == "drawers" && column.name == "ssc_facts"
    ));
}

#[test]
fn upgrade_path_accepts_only_fresh_floor_and_current() {
    assert_eq!(upgrade_path(0), SchemaUpgradePath::Fresh);
    assert_eq!(upgrade_path(10), SchemaUpgradePath::Upgrade { from: 10 });
    assert_eq!(upgrade_path(19), SchemaUpgradePath::Upgrade { from: 19 });
    assert_eq!(upgrade_path(20), SchemaUpgradePath::Upgrade { from: 20 });
    assert_eq!(upgrade_path(21), SchemaUpgradePath::Upgrade { from: 21 });
    assert_eq!(upgrade_path(22), SchemaUpgradePath::Upgrade { from: 22 });
    assert_eq!(upgrade_path(23), SchemaUpgradePath::Upgrade { from: 23 });
    assert_eq!(upgrade_path(24), SchemaUpgradePath::Upgrade { from: 24 });
    assert_eq!(upgrade_path(25), SchemaUpgradePath::Current);
    for found in [1, 9, 11, 12, 13, 14, 15, 16, 17, 18, 26] {
        assert_eq!(upgrade_path(found), SchemaUpgradePath::Unsupported { found });
    }
}
