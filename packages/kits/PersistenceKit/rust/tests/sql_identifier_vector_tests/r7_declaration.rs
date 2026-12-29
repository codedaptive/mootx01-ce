// codechi:test zit
//! R7: the declaration check refuses bad tables and checks in declaration order.

use persistence_kit::schema::{ColumnDeclaration, IndexDeclaration, Migration, SchemaOperation};
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// R7: the declaration check, called directly
// ─────────────────────────────────────────────────────────────────

/// R7 (R1): a declaration with a table named `a"b` is refused with that name.
/// The backends refuse the same declaration with the same payload (see
/// `table_name_registration_tests/`).
#[test]
fn r7_r1_declaration_refuses_a_table_name_with_a_double_quote() {
    assert_eq!(schema(vec![table(r#"a"b"#)]).validate_table_names(), Err(refused(r#"a"b"#)));
}

/// R7 (R2): a declaration with a table named `9abc` is refused with that name.
#[test]
fn r7_r2_declaration_refuses_a_table_name_that_starts_with_a_digit() {
    assert_eq!(schema(vec![table("9abc")]).validate_table_names(), Err(refused("9abc")));
}

/// R7 (R3): a declaration whose index names the table `bad-name` is refused
/// with that name, even though its one table is valid.
#[test]
fn r7_r3_declaration_refuses_an_index_on_a_bad_table() {
    let bad_index = IndexDeclaration::new("idx_bad", "bad-name", vec!["id".to_string()]);
    let declared = schema(vec![table("t_ok")]).with_indices(vec![bad_index]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (R4): a declaration whose migration creates the table `x"y` is refused
/// with that name, even though its current tables are valid.
#[test]
fn r7_r4_declaration_refuses_a_create_table_in_a_migration() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table(r#"x"y"#))],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused(r#"x"y"#)));
}

/// R7 (R5): with tables `t_ok`, `a"b`, `9abc` in that order, the first failing
/// name in declaration order is `a"b`, not `9abc`.
#[test]
fn r7_r5_declaration_names_the_first_failing_table_in_declaration_order() {
    let declared = schema(vec![table("t_ok"), table(r#"a"b"#), table("9abc")]);
    assert_eq!(declared.validate_table_names(), Err(refused(r#"a"b"#)));
}

/// R7 (order): the tables are checked before the indices, and the indices
/// before the migrations. A bad table name wins over a bad index name, and a
/// bad index name wins over a bad migration name, even when the bad name
/// listed later would have been reported first in another order.
#[test]
fn r7_checks_tables_then_indices_then_migrations() {
    let bad_index = IndexDeclaration::new("idx_bad", "idx-table", vec!["id".to_string()]);
    let bad_migration = Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table("mig-table"))],
    };

    let tables_before_indices = schema(vec![table("tab-first")]).with_indices(vec![bad_index.clone()]);
    assert_eq!(
        tables_before_indices.validate_table_names(),
        Err(refused("tab-first")),
        "a bad table name must be reported before a bad index name"
    );

    let indices_before_migrations = schema(vec![table("t_ok")])
        .with_indices(vec![bad_index])
        .with_migrations(vec![bad_migration]);
    assert_eq!(
        indices_before_migrations.validate_table_names(),
        Err(refused("idx-table")),
        "a bad index name must be reported before a bad migration name"
    );
}

/// R7 (order, operations): within one migration the operations are checked in
/// array order, so the first bad name in the list is the one reported even when
/// a later operation carries a bad name too.
#[test]
fn r7_checks_operations_in_array_order() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![
            SchemaOperation::DropTable { name: "first-bad".to_string() },
            SchemaOperation::DropTable { name: "second-bad".to_string() },
        ],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("first-bad")));
}

/// R7 (order, migrations): the migrations are checked in array order, so an
/// earlier migration's bad name is reported before a later migration's.
#[test]
fn r7_checks_migrations_in_array_order() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::DropTable { name: "mig-one-bad".to_string() }],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::DropTable { name: "mig-two-bad".to_string() }],
        },
    ]);
    assert_eq!(declared.validate_table_names(), Err(refused("mig-one-bad")));
}

/// R7 (valid): a declaration whose tables, index and migration operations all
/// name valid tables is accepted. Passing this shows the other R7 cases fail
/// because of the bad name, not because the check refuses everything.
#[test]
fn r7_valid_declaration_passes() {
    let index = IndexDeclaration::new("idx_ok", "t_ok", vec!["id".to_string()]);
    let declared = schema(vec![table("t_ok")])
        .with_indices(vec![index])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::CreateTable(table("t_next"))],
        }]);
    assert_eq!(declared.validate_table_names(), Ok(()));
}

/// R7 (valid, every operation kind): a declaration whose migrations carry every
/// operation variant, each naming valid tables, passes. `DropIndex` and `Custom`
/// name no table, so they must pass without one being checked.
#[test]
fn r7_valid_declaration_with_every_operation_kind_passes() {
    let index = IndexDeclaration::new("idx_ok", "t_ok", vec!["id".to_string()]);
    let declared = schema(vec![table("t_ok")]).with_indices(vec![index.clone()]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![
            SchemaOperation::CreateTable(table("t_next")),
            SchemaOperation::DropTable { name: "t_next".to_string() },
            SchemaOperation::RebuildTable { name: "t_ok".to_string() },
            SchemaOperation::AddColumn {
                table: "t_ok".to_string(),
                column: ColumnDeclaration::text("c").nullable(),
            },
            SchemaOperation::DropColumn { table: "t_ok".to_string(), column_name: "c".to_string() },
            SchemaOperation::RenameColumn { table: "t_ok".to_string(), from: "c".to_string(), to: "d".to_string() },
            SchemaOperation::AddIndex(index),
            SchemaOperation::DropIndex { name: "idx_ok".to_string() },
            SchemaOperation::Custom { sqlite: None, postgresql: None },
        ],
    }]);
    assert_eq!(declared.validate_table_names(), Ok(()));
}
