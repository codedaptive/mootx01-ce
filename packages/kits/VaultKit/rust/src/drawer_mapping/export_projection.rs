use crate::note_ir::NoteIR;
use uuid::Uuid;

// MARK: - ExportProjection

/// The notes an export projects, the per-tier drawer exclusion counts the
/// privacy-tier rules produced, and each exported note's drawer row id by
/// lineage. Drawer exclusions are reported, never silent (zero-loss reporting
/// symmetry with C-13); KG facts the tier rules drop from an exported drawer
/// are not counted.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportProjection {
    /// Drawers that passed the scope filters AND the tier rules, projected
    /// to `NoteIR`.
    pub notes: Vec<NoteIR>,
    /// Secret-tier drawers the scope filters admitted but the bulk channel
    /// excluded. Secret never rides bulk export, under any scope.
    pub excluded_secret_tier: usize,
    /// Private-tier (`Restricted`) drawers the scope filters admitted but
    /// the bulk channel excluded because the scope does not carry the
    /// explicit private-tier opt-in (`includes_private_tier`).
    pub excluded_private_tier: usize,
    /// Each exported note's lineage (its `moot_id`) to the `id` of the drawer
    /// row it was rendered from. Should two exported rows share a lineage, the
    /// first in recall order is kept.
    pub drawer_id_by_lineage: std::collections::HashMap<Uuid, String>,
}
