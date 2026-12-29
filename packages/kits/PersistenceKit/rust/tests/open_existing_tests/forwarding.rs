// codechi:test zit
//! The forwarding wrappers answer open_existing from their inner store.

use std::sync::Arc;
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// The forwarding wrappers. Gated like the wrappers themselves.
// ─────────────────────────────────────────────────────────────────

#[cfg(feature = "test-support")]
mod wrappers {
    use super::*;
    use persistence_kit::test_support::{BlockHandleOnlyStorage, FaultCell, FaultingStorage};

    /// An InMemory store where kit `legacy` is open at 3 with its table, so
    /// `open_existing` of the same declaration succeeds on it.
    fn opened_inner() -> Arc<dyn Storage> {
        let inner: Arc<dyn Storage> = Arc::new(inmemory());
        inner.open(&legacy_at(3)).expect("kit legacy opens at 3");
        inner
    }

    /// `open_existing` forwards to the inner store. Its registration answers `Ok`,
    /// and its refusal comes through unchanged.
    #[test]
    fn faulting_storage_forwards_open_existing() {
        let wrapper = FaultingStorage::new(opened_inner(), FaultCell::for_table("nothing"));
        assert_eq!(wrapper.open_existing(&legacy_at(3)), Ok(()), "the inner registration answers");
        assert_eq!(
            wrapper.open_existing(&legacy_at(4)),
            Err(requires_migration(3, 4)),
            "the inner refusal comes through unchanged"
        );
    }

    /// `open_existing` forwards to the inner store.
    #[test]
    fn block_handle_only_storage_forwards_open_existing() {
        let wrapper = BlockHandleOnlyStorage::new(opened_inner());
        assert_eq!(wrapper.open_existing(&legacy_at(3)), Ok(()), "the inner registration answers");
        assert_eq!(
            wrapper.open_existing(&legacy_at(4)),
            Err(requires_migration(3, 4)),
            "the inner refusal comes through unchanged"
        );
    }
}
