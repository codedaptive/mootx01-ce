// codechi:test zit
//! The forwarding wrappers answer the ledger-version reads from their inner store.

use crate::common::ScratchDir;
use persistence_kit::{SchemaLedgerVersion, Storage};
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// G12: the forwarding wrappers answer from their inner SQLite store, not with
// the trait default. Gated like the wrappers themselves.
// ─────────────────────────────────────────────────────────────────

#[cfg(feature = "test-support")]
mod wrappers {
    use super::*;
    use std::sync::Arc;
    use persistence_kit::test_support::{BlockHandleOnlyStorage, FaultCell, FaultingStorage};

    /// `Absent` before the open and `Version(1)` after it come through the
    /// wrapper.
    fn assert_wrapper_forwards(wrapper: &dyn Storage) {
        assert_eq!(
            wrapper.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "the inner Absent comes through"
        );
        wrapper.open(&schema_with_t(1)).expect("kit k opens at version 1 through the wrapper");
        assert_eq!(
            wrapper.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Version(1)),
            "the inner Version(1) comes through"
        );
    }

    /// `FaultingStorage` forwards `schema_ledger_version_for`.
    #[test]
    fn faulting_storage_forwards_schema_ledger_version_for() {
        let dir = ScratchDir::new("slv_wrap_faulting");
        let inner: Arc<dyn Storage> = Arc::new(sqlite_at(&dir.file("estate.sqlite")));
        let wrapper = FaultingStorage::new(inner, FaultCell::for_table("nothing"));
        assert_wrapper_forwards(&wrapper);
    }

    /// `BlockHandleOnlyStorage` forwards `schema_ledger_version_for`.
    #[test]
    fn block_handle_only_storage_forwards_schema_ledger_version_for() {
        let dir = ScratchDir::new("slv_wrap_block_handle");
        let inner: Arc<dyn Storage> = Arc::new(sqlite_at(&dir.file("estate.sqlite")));
        let wrapper = BlockHandleOnlyStorage::new(inner);
        assert_wrapper_forwards(&wrapper);
    }
}
