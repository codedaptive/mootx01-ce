// codechi:test zit
//! The forwarding wrappers answer table_exists from their inner store.

use std::sync::Arc;
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// The forwarding wrappers answer from their inner store, not with the trait
// default. Gated like the wrappers themselves.
// ─────────────────────────────────────────────────────────────────

#[cfg(feature = "test-support")]
mod wrappers {
    use super::*;
    use persistence_kit::test_support::{BlockHandleOnlyStorage, FaultCell, FaultingStorage};

    /// An InMemory store that holds `t`, returned as the trait object the
    /// wrappers take.
    fn inner_with_t() -> Arc<dyn Storage> {
        let inner: Arc<dyn Storage> = Arc::new(inmemory());
        inner.open(&schema(1, vec![table("t")])).expect("kit declares t");
        inner
    }

    /// `table_exists` forwards to the inner store, so both the present and the
    /// absent answer come through.
    #[test]
    fn faulting_storage_forwards_table_exists() {
        let wrapper = FaultingStorage::new(inner_with_t(), FaultCell::for_table("nothing"));
        assert_eq!(wrapper.table_exists("t"), Ok(true), "the inner answer comes through");
        assert_eq!(wrapper.table_exists("nope"), Ok(false), "the inner answer comes through");
    }

    /// `table_exists` forwards to the inner store.
    #[test]
    fn block_handle_only_storage_forwards_table_exists() {
        let wrapper = BlockHandleOnlyStorage::new(inner_with_t());
        assert_eq!(wrapper.table_exists("t"), Ok(true), "the inner answer comes through");
        assert_eq!(wrapper.table_exists("nope"), Ok(false), "the inner answer comes through");
    }
}
