// codechi:test zit
use crate::common;
use common::ScratchDir;
use persistence_kit::schema::{ColumnDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;
use super::support_existing::*;

mod sqlite_refusals {
    use super::*;

    #[test]
    fn refuses_column_with_quote() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r1");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_column(r#"a"b"#), r#"a"b"#, || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_column_with_hyphen() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r2");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_column("bad-name"), "bad-name", || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_column_with_leading_digit() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r3");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_column("1col"), "1col", || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_column_with_non_ascii_letter() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r4");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_column("\u{e9}"), "\u{e9}", || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_index_name_with_quote() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r5");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_index(r#"idx"x"#, &["c_1"]), r#"idx"x"#, || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_index_column_with_quote() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r6");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        assert_open_refused(&storage, &declaration_with_index("idx_ok", &["c_1", r#"c"d"#]), r#"c"d"#, || {
            sqlite_has_table(&path, "t_ok")
        });
    }

    #[test]
    fn refuses_add_column_with_quote() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r7");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        let operation = SchemaOperation::AddColumn {
            table: "t_ok".to_string(),
            column: ColumnDeclaration::text(r#"x"y"#).nullable(),
        };
        assert_migrate_refused(&storage, operation, r#"x"y"#);
        assert!(!sqlite_has_column(&path, "t_ok", r#"x"y"#), "the refused column must not be added");
    }

    #[test]
    fn refuses_rename_column_target_with_hyphen() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r8");
        let path = dir.file("estate.db");
        let storage = sqlite_at(&path);
        let operation = SchemaOperation::RenameColumn {
            table: "t_ok".to_string(),
            from: "c_1".to_string(),
            to: "new-name".to_string(),
        };
        assert_migrate_refused(&storage, operation, "new-name");
        assert!(sqlite_has_column(&path, "t_ok", "c_1"), "the rename must not run: c_1 is still there");
        assert!(!sqlite_has_column(&path, "t_ok", "new-name"), "the rename must not run: new-name is absent");
    }

    #[test]
    fn refuses_drop_index_name_with_semicolon() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r9");
        let storage = sqlite_at(&dir.file("estate.db"));
        assert_migrate_refused(&storage, SchemaOperation::DropIndex { name: "idx;drop".to_string() }, "idx;drop");
    }

    #[test]
    fn refuses_column_with_quote_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r1_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_column(r#"a"b"#), r#"a"b"#);
    }

    #[test]
    fn refuses_column_with_hyphen_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r2_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_column("bad-name"), "bad-name");
    }

    #[test]
    fn refuses_column_with_leading_digit_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r3_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_column("1col"), "1col");
    }

    #[test]
    fn refuses_column_with_non_ascii_letter_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r4_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_column("\u{e9}"), "\u{e9}");
    }

    #[test]
    fn refuses_index_name_with_quote_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r5_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_index(r#"idx"x"#, &["c_1"]), r#"idx"x"#);
    }

    #[test]
    fn refuses_index_column_with_quote_on_existing() {
        let dir = ScratchDir::new("tnr_sqlite_c2_r6_existing");
        let path = dir.file("estate.db");
        assert_refused_on_existing(&path, &declaration_with_index("idx_ok", &["c_1", r#"c"d"#]), r#"c"d"#);
    }


    #[test]
    fn accepts_reserved_word_column_and_round_trips_a_row() {
        let dir = ScratchDir::new("tnr_sqlite_c2_pass");
        let storage = sqlite_at(&dir.file("estate.db"));
        storage.open(&pass_declaration()).expect("the valid declaration registers");
        assert_pass_round_trip(&storage);
    }
}
