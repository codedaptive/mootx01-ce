use super::*;

/// What `settle_tiers` decided before anything is created: the sidecar to
/// write once the estate exists (only when passwords were entered), and the
/// notice to print after the success line.
pub(super) struct TierPlan {
    pub(super) to_save: Option<SensitivityHashes>,
    pub(super) notice: Option<String>,
}
