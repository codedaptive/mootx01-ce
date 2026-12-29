// codechi:test zit
//! The PostgreSQL C2 vectors.

use persistence_kit::schema::{ColumnDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;

/// The PostgreSQL C2 vectors. Each case runs in a database of its own.
mod postgres_refusals {
    use super::*;

    /// R1 (PostgreSQL): a column named `a"b` is refused by name at `open`,
    /// before any DDL runs. No `t_ok` is created and no version meta table
    /// is written.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn refuses_column_with_quote() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(storage.open(&declaration_with_column(r#"a"b"#)), Err(refused(r#"a"b"#)));
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R2 (PostgreSQL): a column named `bad-name` is refused by name at `open`.
    #[test]
    fn refuses_column_with_hyphen() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(storage.open(&declaration_with_column("bad-name")), Err(refused("bad-name")));
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R3 (PostgreSQL): a column named `1col` is refused by name at `open`.
    #[test]
    fn refuses_column_with_leading_digit() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(storage.open(&declaration_with_column("1col")), Err(refused("1col")));
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R4 (PostgreSQL): a column named `é` (U+00E9) is refused by name at
    /// `open`. The rule is ASCII only.
    #[test]
    fn refuses_column_with_non_ascii_letter() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(storage.open(&declaration_with_column("\u{e9}")), Err(refused("\u{e9}")));
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R5 (PostgreSQL): an index named `idx"x` on `t_ok(c_1)` is refused by
    /// its name. `t_ok` is not created.
    #[test]
    fn refuses_index_name_with_quote() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(
            storage.open(&declaration_with_index(r#"idx"x"#, &["c_1"])),
            Err(refused(r#"idx"x"#))
        );
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R6 (PostgreSQL): an index `idx_ok` on `t_ok` that lists the column
    /// `c"d` is refused by that column name. `t_ok` is not created.
    #[test]
    fn refuses_index_column_with_quote() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_eq!(
            storage.open(&declaration_with_index("idx_ok", &["c_1", r#"c"d"#])),
            Err(refused(r#"c"d"#))
        );
        assert_nothing_left_behind(&db, &["t_ok"]);
    }

    /// R7 (PostgreSQL): a hop that adds column `x"y` to `t_ok` is refused by
    /// that name. The stored version stays 1 and the column is not added.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn refuses_add_column_with_quote() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        let operation = SchemaOperation::AddColumn {
            table: "t_ok".to_string(),
            column: ColumnDeclaration::text(r#"x"y"#).nullable(),
        };
        assert_migrate_refused(&storage, operation, r#"x"y"#);
        assert!(!pg_has_column(&db, "t_ok", r#"x"y"#), "the refused column must not be added");
    }

    /// R8 (PostgreSQL): a hop that renames `t_ok.c_1` to `new-name` is refused
    /// by the target name. The stored version stays 1, `c_1` is still there
    /// and `new-name` is not.
    #[test]
    fn refuses_rename_column_target_with_hyphen() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        let operation = SchemaOperation::RenameColumn {
            table: "t_ok".to_string(),
            from: "c_1".to_string(),
            to: "new-name".to_string(),
        };
        assert_migrate_refused(&storage, operation, "new-name");
        assert!(pg_has_column(&db, "t_ok", "c_1"), "the rename must not run: c_1 is still there");
        assert!(!pg_has_column(&db, "t_ok", "new-name"), "the rename must not run: new-name is absent");
    }

    /// R9 (PostgreSQL): a hop that drops index `idx;drop` is refused by that
    /// name, and the stored version stays 1.
    #[test]
    fn refuses_drop_index_name_with_semicolon() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        assert_migrate_refused(&storage, SchemaOperation::DropIndex { name: "idx;drop".to_string() }, "idx;drop");
    }

    /// Pass vector (PostgreSQL): `t_ok` with columns `c_1`, `_c` and the
    /// reserved word `order`, indexed on `c_1` and on `order`, registers; a
    /// row written through the row store reads back with its `order` value.
    /// The DDL must quote every declared name for this to hold.
    #[test]
    fn accepts_reserved_word_column_and_round_trips_a_row() {
        let Some(db) = url() else { return };
        let storage = storage_at(&db);
        storage.open(&pass_declaration()).expect("the valid declaration registers");
        assert_pass_round_trip(&storage);
    }
}
