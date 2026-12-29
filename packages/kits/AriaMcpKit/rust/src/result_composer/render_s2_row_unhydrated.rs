//! `render_s2_row_unhydrated`: the S2 fallback row for an id-only hit.

use super::{render_s2_row, CandidateRowData, NO_SUBJECT_MARKER};

/// Render an S2 fallback row for an unhydrated hit (id only).
/// All optional fields render their absence placeholder.
pub fn render_s2_row_unhydrated(id: &str) -> String {
    // Subject uses NO_SUBJECT_MARKER so absence is visible (subject-debt signal).
    let row = CandidateRowData::new(
        id,
        Some(NO_SUBJECT_MARKER),
        None::<String>,
        None::<String>,
        "-",
        None,
    );
    render_s2_row(&row)
}
