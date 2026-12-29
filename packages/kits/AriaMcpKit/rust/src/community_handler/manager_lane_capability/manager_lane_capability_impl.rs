//! `impl ManagerLaneCapability`: the serve's issue and the `test-seams` constructor.

use super::ManagerLaneCapability;

impl ManagerLaneCapability {
    /// The serve's one capability; only the hand-off and this crate's own
    /// unit tests call it.
    pub(crate) fn issue() -> Self {
        ManagerLaneCapability { _sealed: () }
    }

    /// A capability for this crate's `rust/tests` programs, the twin of
    /// Swift's `@_spi(FirstPartyTestRoot)` test entry. Compiled only with the
    /// `test-seams` feature; in this repository only this crate's own
    /// dev-dependency enables it, but any crate that enables the feature on
    /// its dependency gets this constructor.
    #[cfg(feature = "test-seams")]
    pub fn for_testing() -> Self {
        ManagerLaneCapability { _sealed: () }
    }
}
