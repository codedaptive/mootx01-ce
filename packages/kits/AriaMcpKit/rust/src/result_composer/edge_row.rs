//! `EdgeRow`, one S5 graph-edge row.

use super::CandidateRowData;

/// One edge row for the S5 graph-edge surface (§11.8).
/// The far endpoint renders the S2 pick fields (UUID, subject, first sentence,
/// SSC, event time) without a score column.
pub struct EdgeRow {
    pub tunnel_id: String,
    /// The edge kind/label. Lifecycle suffix "(lifecycle)" appended when not active.
    pub kind_label: String,
    /// Lifecycle; None or "active" = no suffix appended to kind_label.
    pub lifecycle: Option<String>,
    /// Far endpoint rendered as S2 pick fields.
    pub far_endpoint: CandidateRowData,
}
