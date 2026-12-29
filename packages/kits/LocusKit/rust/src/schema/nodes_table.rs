use super::*;

// ---------------------------------------------------------------------------
// nodes
// ---------------------------------------------------------------------------

/// Container nodes for the estate's containment tree. Estate
/// (depth 0), wing (depth 1), room (depth 2), chest (depth 3, ADR-026).
/// Drawers reference their parent via `parent_node_id` on the drawers table:
/// the room, or a chest below it (NT-L2). The `merkle_root` column stores a
/// 32-byte BLOB populated by the Merkle rollup on every capture, expunge,
/// and withdraw.
///
/// HLC columns (`created_hlc`, `tombstoned_hlc`) are tagged with
/// ColumnRole so PersistenceKit's as-of filter operates over nodes
/// identically to drawers.
pub(super) fn nodes_table() -> TableDeclaration {
    TableDeclaration {
        name: "nodes".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("parent_id").nullable(),
            ColumnDeclaration::text("display_name"),
            ColumnDeclaration::text("lookup_name"),
            ColumnDeclaration::int("depth"),
            ColumnDeclaration::int("lifecycle"),
            ColumnDeclaration::created_hlc("created_hlc"),
            ColumnDeclaration::tombstoned_hlc("tombstoned_hlc"),
            ColumnDeclaration::timestamp("tombstoned_at").nullable(),
            ColumnDeclaration::blob("merkle_root").nullable(),
            ColumnDeclaration::timestamp("created_at"),
            ColumnDeclaration::timestamp("updated_at"),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
