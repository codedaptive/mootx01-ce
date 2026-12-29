// codechi:test zit

use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, Storage, StoragePredicate};
use std::collections::BTreeMap;
use super::support::*;

#[test]
fn postgres_ladder_hole_is_refused() {
    let Some(url) = url() else { return };
    let base = ladder_table(vec![ColumnDeclaration::uuid("id")]);
    let (storage, _) = open_with(&url, &SchemaDeclaration::new("PgLadderHole", 2, base.clone()));
    let holed = SchemaDeclaration::new("PgLadderHole", 4, base).with_migrations(vec![
        Migration { from_version: 1, to_version: 2, operations: vec![] },
        Migration { from_version: 3, to_version: 4, operations: vec![] },
    ]);
    let err = crate::admitted::pg(&storage, &holed).expect_err("a hole is refused");
    eprintln!("postgres_ladder_hole_is_refused: {err:?}");
    assert!(matches!(err, StorageError::MigrationFailed { version: 2, .. }), "{err:?}");
    assert_eq!(storage.current_schema_version_for("PgLadderHole").unwrap(), 2, "nothing changed");
}

#[test]
fn postgres_failed_hop_rolls_back_and_earlier_hops_stay() {
    let Some(url) = url() else { return };
    let (storage, namespace) =
        open_with(&url, &SchemaDeclaration::new("PgFailedHop", 1, ladder_table(vec![ColumnDeclaration::uuid("id")])));
    let add = |name: &str| SchemaOperation::AddColumn {
        table: "hop_items".into(),
        column: ColumnDeclaration::text(name).nullable(),
    };
    let v3 = SchemaDeclaration::new("PgFailedHop", 3, ladder_table(vec![ColumnDeclaration::uuid("id")]))
        .with_migrations(vec![
            Migration { from_version: 1, to_version: 2, operations: vec![add("kept")] },
            Migration {
                from_version: 2,
                to_version: 3,
                operations: vec![
                    add("rolled_back"),
                    SchemaOperation::Custom { sqlite: None, postgresql: Some("SELECT 1/0".into()) },
                ],
            },
        ]);
    match crate::admitted::pg(&storage, &v3) {
        Err(StorageError::MigrationFailed { version, .. }) => assert_eq!(version, 3),
        other => panic!("expected MigrationFailed for 3, got {other:?}"),
    }
    assert_eq!(storage.current_schema_version_for("PgFailedHop").unwrap(), 2, "hop 1 -> 2 stays committed");
    let mut client = postgres::Client::connect(&url, postgres::NoTls).expect("raw client");
    let columns: Vec<String> = client
        .query(
            "SELECT column_name FROM information_schema.columns WHERE table_schema = $1 AND table_name = 'hop_items' ORDER BY ordinal_position",
            &[&namespace],
        )
        .expect("columns")
        .iter()
        .map(|r| r.get(0))
        .collect();
    eprintln!("postgres_failed_hop_rolls_back_and_earlier_hops_stay: columns {columns:?}");
    assert_eq!(columns, vec!["id".to_string(), "kept".to_string()]);
    assert_eq!(storage.current_schema_version().unwrap(), 2);
}
