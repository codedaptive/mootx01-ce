//! `V2ReclassifyFdcReport`: the typed report of one reclassify run.

use super::V2FdcReclassifyChange;

/// Typed report for one `moot_reclassify_fdc` run. 20 properties, as in the `moot_reclassify_fdc` Output of ARIA_MCP_INTERFACE.
#[derive(Debug, Clone, PartialEq)]
pub struct V2ReclassifyFdcReport {
    /// True when the run wrote anchor changes.
    pub applied: bool,
    /// Resolved mode: "suspectOnly", "all" or "scorer".
    pub mode: String,
    /// UUID of the estate scanned.
    pub estate_id: uuid::Uuid,
    /// Human-readable estate name (from OpenEstate.estate_name).
    /// Used by the compact-text builder to emit "estate: {name} [{uuid}]".
    pub estate_name: String,
    /// FDC classifier data version string (non-empty).
    pub fdc_data_version: String,
    /// FDC recalculation version string (non-empty).
    pub fdc_recalculation_version: String,
    /// Scan cap from the request, if any. Carried here so the compact-text
    /// builder can emit the " (limit N)" suffix on the "scanned:" line.
    pub limit: Option<u64>,
    /// Active drawers examined.
    pub scanned: u64,
    /// Anchors that re-derived identically (code and QID both unchanged).
    pub unchanged: u64,
    /// Drawers whose content was blank at scan time.
    pub empty_content: u64,
    /// Anchors the mode admitted as candidates.
    pub candidates: u64,
    /// Anchors written; 0 on a dry run.
    pub updated: u64,
    /// Candidates on a dry run; 0 when applied.
    pub would_update: u64,
    /// Candidates whose new code is the "000" sentinel.
    pub unclassified_after: u64,
    /// Changed anchors the mode declined to repair.
    pub skipped_non_candidate_changes: u64,
    /// Floor stamp status. A deterministic run sets one of the five verbatim
    /// strings in the `moot_reclassify_fdc` Output of ARIA_MCP_INTERFACE; the learned scorer sets "skipped: learned
    /// scorer does not set deterministic floor".
    pub floor_stamp: String,
    /// Estate floor before the run; None when no floor was stored.
    pub estate_recalced_data_version_before: Option<String>,
    /// Estate floor after the run; None when no floor was written.
    pub estate_recalced_data_version_after: Option<String>,
    /// Change list, capped at 25 entries, in scan order.
    pub changes: Vec<V2FdcReclassifyChange>,
    /// candidates − changes.len(); 0 when nothing was cut.
    pub changes_omitted: u64,
}
