// merge_report.rs — MergeReport, the outcome of a selective merge.

/// Outcome of a selective `glk_merge_drawers`. `conflicts` is reserved
/// (always empty).
#[derive(Debug, Clone, PartialEq)]
pub struct MergeReport {
    pub merged: Vec<String>,
    pub conflicts: Vec<String>,
    pub skipped: Vec<String>,
}
