//! Setup for the candidate checks: the indexed and keyed stores.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Candidates: the index answers text only, so numeric predicates scan
// ─────────────────────────────────────────────────────────────────

/// The `indexed` table: text key `tag`, nullable text `t` under a declared
/// index, nullable int `i` and float `f`.
pub(super) fn indexed_store() -> InMemoryStorage {
    let table = TableDeclaration::new(
        INDEXED,
        vec![
            ColumnDeclaration::text("tag"),
            ColumnDeclaration::text("t").nullable(),
            ColumnDeclaration::int("i").nullable(),
            ColumnDeclaration::float("f").nullable(),
        ],
        vec!["tag".to_string()],
    );
    let index = IndexDeclaration::new("idx_indexed_t", INDEXED, vec!["t".to_string()]);
    open_table(
        table,
        vec![index],
        vec![
            row("a", &[("t", text("x")), ("i", int(5))]),
            row("b", &[("t", text("x")), ("i", int(9)), ("f", float(5.0))]),
            row("c", &[("t", text("y")), ("i", int(5))]),
            row("d", &[("t", TypedValue::Null), ("i", int(5)), ("f", nan())]),
        ],
    )
}

/// The `keyed` table: integer primary key `id`, and text `tag`.
pub(super) fn keyed_store() -> InMemoryStorage {
    let table = TableDeclaration::new(
        KEYED,
        vec![ColumnDeclaration::int("id"), ColumnDeclaration::text("tag")],
        vec!["id".to_string()],
    );
    open_table(
        table,
        Vec::new(),
        vec![
            row_of(&[("id", int(2)), ("tag", text("two"))]),
            row_of(&[("id", int(5)), ("tag", text("five"))]),
        ],
    )
}
