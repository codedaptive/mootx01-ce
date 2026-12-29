use crate::{audit_layout_ladder, AUDIT_LAYOUT_KIT_ID};
use persistence_kit::schema::SchemaOperation;

#[test]
fn audit_layout_ladder_hop_text_is_the_shared_fixture() {
    let ladder = audit_layout_ladder();
    assert_eq!(ladder.kit_id, AUDIT_LAYOUT_KIT_ID);
    assert_eq!(ladder.version, 1);
    assert!(ladder.tables.is_empty(), "the ladder declares no tables");
    assert_eq!(ladder.migrations.len(), 1, "one hop, 0 -> 1");
    let migration = &ladder.migrations[0];
    assert_eq!((migration.from_version, migration.to_version), (0, 1));
    assert_eq!(migration.operations.len(), 1, "the hop is one operation");
    let SchemaOperation::Custom { sqlite, postgresql } = &migration.operations[0] else {
        panic!("the hop is a Custom operation, got {:?}", migration.operations[0]);
    };
    assert_eq!(sqlite, &None, "the hop runs nothing on SQLite");
    let text = postgresql.as_deref().expect("the hop carries PostgreSQL text");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Tests/Conformance/postgres_audit_layout_conversion.sql");
    let fixture = std::fs::read_to_string(path).expect("shared fixture");
    let expected = fixture.strip_suffix('\n').unwrap_or(&fixture);
    assert_eq!(text, expected, "the hop's SQL is the shared fixture, byte for byte");
}
