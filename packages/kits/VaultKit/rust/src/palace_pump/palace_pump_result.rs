use super::PalacePumpItemResult;

/// The result of a full pump run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalacePumpResult {
    /// One result per note drained and written.
    pub items: Vec<PalacePumpItemResult>,
    /// Secret-tier drawers the substrate withheld from the projection.
    pub withheld_secret_tier: usize,
}

impl PalacePumpResult {
    /// Notes that wrote AND verified by round-trip fetch.
    pub fn verified_count(&self) -> usize {
        self.items.iter().filter(|i| i.verified).count()
    }
    /// Notes whose write failed (no assigned id).
    pub fn failed_count(&self) -> usize {
        self.items.iter().filter(|i| i.drawer_id.is_none()).count()
    }
}
