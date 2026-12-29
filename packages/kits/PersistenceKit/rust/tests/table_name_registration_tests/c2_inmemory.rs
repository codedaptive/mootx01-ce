// codechi:test zit
//! The InMemory C2 vectors.

use persistence_kit::schema::{ColumnDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;

/// The InMemory C2 vectors. InMemory has no column listing, so the migration
/// cases check the exact refusal and the stored version.
mod inmemory_refusals {
    use super::*;

    /// R1 (InMemory): a column named `a"b` is refused by name at `open`. No
    /// `t_ok` is held and the stored version stays 0.
    #[test]
    fn refuses_column_with_quote() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_column(r#"a"b"#), r#"a"b"#, || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R2 (InMemory): a column named `bad-name` is refused by name at `open`.
    #[test]
    fn refuses_column_with_hyphen() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_column("bad-name"), "bad-name", || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R3 (InMemory): a column named `1col` is refused by name at `open`.
    #[test]
    fn refuses_column_with_leading_digit() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_column("1col"), "1col", || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R4 (InMemory): a column named `é` (U+00E9) is refused by name at `open`.
    #[test]
    fn refuses_column_with_non_ascii_letter() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_column("\u{e9}"), "\u{e9}", || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R5 (InMemory): an index named `idx"x` on `t_ok(c_1)` is refused by its
    /// name. `t_ok` is not held.
    #[test]
    fn refuses_index_name_with_quote() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_index(r#"idx"x"#, &["c_1"]), r#"idx"x"#, || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R6 (InMemory): an index `idx_ok` on `t_ok` that lists the column `c"d`
    /// is refused by that column name. `t_ok` is not held.
    #[test]
    fn refuses_index_column_with_quote() {
        let storage = inmemory();
        assert_open_refused(&storage, &declaration_with_index("idx_ok", &["c_1", r#"c"d"#]), r#"c"d"#, || {
            inmemory_has_table(&storage, "t_ok")
        });
    }

    /// R7 (InMemory): a hop that adds column `x"y` to `t_ok` is refused by
    /// that name, and the stored version stays 1.
    #[test]
    fn refuses_add_column_with_quote() {
        let storage = inmemory();
        let operation = SchemaOperation::AddColumn {
            table: "t_ok".to_string(),
            column: ColumnDeclaration::text(r#"x"y"#).nullable(),
        };
        assert_migrate_refused(&storage, operation, r#"x"y"#);
    }

    /// R8 (InMemory): a hop that renames `t_ok.c_1` to `new-name` is refused
    /// by the target name, and the stored version stays 1. InMemory's
    /// `RenameColumn` changes no state, so the refusal is the only check this
    /// case can observe.
    #[test]
    fn refuses_rename_column_target_with_hyphen() {
        let storage = inmemory();
        let operation = SchemaOperation::RenameColumn {
            table: "t_ok".to_string(),
            from: "c_1".to_string(),
            to: "new-name".to_string(),
        };
        assert_migrate_refused(&storage, operation, "new-name");
    }

    /// R9 (InMemory): a hop that drops index `idx;drop` is refused by that
    /// name, and the stored version stays 1.
    #[test]
    fn refuses_drop_index_name_with_semicolon() {
        let storage = inmemory();
        assert_migrate_refused(&storage, SchemaOperation::DropIndex { name: "idx;drop".to_string() }, "idx;drop");
    }

    /// Pass vector (InMemory): the reserved-word column `order` and its two
    /// indices register, and a row written through the row store reads back
    /// with its `order` value.
    #[test]
    fn accepts_reserved_word_column_and_round_trips_a_row() {
        let storage = inmemory();
        storage.open(&pass_declaration()).expect("the valid declaration registers");
        assert_pass_round_trip(&storage);
    }
}
