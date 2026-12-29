// codechi:test zit
//! R7: each migration operation names its table.

use persistence_kit::schema::{ColumnDeclaration, IndexDeclaration, Migration, SchemaOperation};
use super::support::*;

/// R7 (ops): a migration operation carrying the table name `bad-name` is
/// refused, for each operation variant that names a table. One case per
/// variant, so a variant the check misses fails by name.
#[test]
fn r7_op_create_table_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table("bad-name"))],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (DropTable): the table name a `DropTable` op carries is checked.
#[test]
fn r7_op_drop_table_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropTable { name: "bad-name".to_string() }],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (AddColumn): the table name an `AddColumn` op carries is checked.
#[test]
fn r7_op_add_column_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: "bad-name".to_string(),
            column: ColumnDeclaration::text("c").nullable(),
        }],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (DropColumn): the table name a `DropColumn` op carries is checked.
#[test]
fn r7_op_drop_column_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropColumn {
            table: "bad-name".to_string(),
            column_name: "c".to_string(),
        }],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (RenameColumn): the table name a `RenameColumn` op carries is checked.
#[test]
fn r7_op_rename_column_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::RenameColumn {
            table: "bad-name".to_string(),
            from: "c".to_string(),
            to: "d".to_string(),
        }],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (AddIndex): the table an `AddIndex` op's index is declared on is checked.
#[test]
fn r7_op_add_index_names_its_table() {
    let index = IndexDeclaration::new("idx_bad", "bad-name", vec!["id".to_string()]);
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddIndex(index)],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}

/// R7 (RebuildTable): the table name a `RebuildTable` op carries is checked.
#[test]
fn r7_op_rebuild_table_names_its_table() {
    let declared = schema(vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::RebuildTable { name: "bad-name".to_string() }],
    }]);
    assert_eq!(declared.validate_table_names(), Err(refused("bad-name")));
}
