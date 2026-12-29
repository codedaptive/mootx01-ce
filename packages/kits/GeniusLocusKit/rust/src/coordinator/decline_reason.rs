//! `EstateCoordinator::decline_reason`: The audit reason a decline records.

use super::*;

impl EstateCoordinator {
    /// The audit reason a decline records.
    pub fn decline_reason(note: Option<&str>) -> String {
        note.map_or_else(|| "declined".to_owned(), |note| format!("declined: {note}"))
    }
}
