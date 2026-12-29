/// The drawer counts of an estate status, each a COUNT query.
///
/// Every count covers the *visible* drawers: not tombstoned
/// (`tombstonedAt IS NULL`) and bulk-exportable. A drawer is bulk-exportable when
/// its sensitivity raw (bits 6–11 of `adjectiveBitmap`) is normal (0) or elevated
/// (16). An undeclared raw reads as secret and is not counted (LOCUSKIT_SPEC § B-8c).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawerStatusCounts {
    /// Visible drawers whose RowState (bits 0–5) is a defined Cluster-A
    /// state: active, pending, contested or accepted (raw 0–3).
    pub active: usize,
    /// Visible drawers with non-empty content: the drawers a subject is
    /// owed for.
    pub subject_eligible: usize,
    /// `subject_eligible` drawers that carry a subject.
    pub subject_bearing: usize,
}
