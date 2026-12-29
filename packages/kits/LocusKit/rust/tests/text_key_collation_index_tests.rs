// codechi:test rit
use locus_kit::schema::schema;
use persistence_kit::layout_signature::layout_signature_text;
use persistence_kit::schema::IndexCollation;
use persistence_kit::types::ColumnType;

#[test]
fn byte_order_indices_are_declared_on_locus_kits_own_tables() {
    let declaration = schema();
    assert_eq!(declaration.version, 25);
    for (name, table, columns) in [
        ("idx_drawers_span_debt_bytes", "drawers", &["tombstonedAt", "id"][..]),
        ("idx_kg_facts_vector_debt_bytes", "kg_facts", &["id"][..]),
        ("idx_kg_facts_vector_holders_bytes", "kg_facts", &["g_state_cluster", "id"][..]),
        ("idx_drawers_active_id_bytes", "drawers", &["id"][..]),
    ] {
        let indices: Vec<_> = declaration.indices.iter().filter(|index| index.name == name).collect();
        assert_eq!(indices.len(), 1, "declarations for {name}");
        let index = indices[0];
        assert_eq!(index.table, table, "table for {name}");
        assert_eq!(index.columns.iter().map(String::as_str).collect::<Vec<_>>(), columns, "columns for {name}");
        assert!(!index.unique, "{name} must not be unique");
        assert_eq!(index.collation, Some(IndexCollation::ByteOrder), "collation for {name}");
        let owned_table = declaration.tables.iter().find(|candidate| candidate.name == table).expect("table belongs to LocusKit");
        let id = owned_table.columns.iter().find(|column| column.name == "id").expect("table has an id");
        assert_eq!(id.column_type, ColumnType::Text, "id type for {table}");
    }
}

#[test]
fn layout_signature_carries_byte_order_collation() {
    let signature = layout_signature_text(&schema());
    for expected in [
        r#"index=idx_drawers_span_debt_bytes table=drawers cols=tombstonedAt,id unique=0 collation=byteOrder where=("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#,
        r#"index=idx_kg_facts_vector_debt_bytes table=kg_facts cols=id unique=0 collation=byteOrder where=("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#,
        r#"index=idx_kg_facts_vector_holders_bytes table=kg_facts cols=g_state_cluster,id unique=0 collation=byteOrder where=("g_state_cluster" >= 16 AND ("operationalBitmap" & 16384) = 16384)"#,
        r#"index=idx_drawers_active_id_bytes table=drawers cols=id unique=0 collation=byteOrder where="tombstonedAt" IS NULL"#,
        r#"index=idx_drawers_span_debt_count table=drawers cols=tombstonedAt,operationalBitmap unique=0 where=("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#,
        r#"index=idx_kg_facts_vector_debt_count table=kg_facts cols=g_state_cluster,operationalBitmap unique=0 where=("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#,
    ] {
        assert_eq!(signature.lines().filter(|line| *line == expected).count(), 1, "signature line: {expected}");
    }
}

#[test]
fn replaced_indices_are_no_longer_declared() {
    let declaration = schema();
    for name in ["idx_drawers_span_debt", "idx_kg_facts_vector_debt", "idx_kg_facts_vector_holders"] {
        assert!(!declaration.indices.iter().any(|index| index.name == name), "obsolete index {name}");
    }
}
