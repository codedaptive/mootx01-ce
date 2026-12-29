//! `V2CeilingSource`: where a core-memory call's sensitivity ceiling comes
//! from.

use super::V2Sensitivity;

/// Where a core-memory call's context takes its sensitivity ceiling from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum V2CeilingSource {
    /// The dependencies' live grant ledger, read once: its tier and its grant id.
    LiveGrant,
    /// A ceiling the caller fixes (`None` is the never-granted tier); no grant.
    Fixed(Option<V2Sensitivity>),
}
