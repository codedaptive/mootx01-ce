//! attestations_table_declaration: the schema declaration of the snapshot attestations table.

use super::SNAPSHOT_ATTESTATIONS_TABLE;
use crate::schema::{ColumnDeclaration, TableDeclaration};

/// The schema declaration of the snapshot attestations table.
/// Kits include it in their SchemaDeclaration.tables array.
pub fn attestations_table_declaration() -> TableDeclaration {
    TableDeclaration::new(
        SNAPSHOT_ATTESTATIONS_TABLE,
        vec![
            ColumnDeclaration::text("snapshot_id"),
            ColumnDeclaration::text("subject_kind"),
            ColumnDeclaration::text("subject_id"),
            ColumnDeclaration::text("merkle_root"),
            ColumnDeclaration::int("key_version").nullable(),
        ],
        vec![
            "snapshot_id".to_string(),
            "subject_kind".to_string(),
            "subject_id".to_string(),
        ],
    )
}
