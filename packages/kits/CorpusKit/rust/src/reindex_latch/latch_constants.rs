// latch_constants.rs: the reindex marker stream and the manifest key that records a rebuild owed.

/// The counts migration checks this stream for live work on standalone stores.
pub const REINDEX_STREAM_ID: &str = "reindex";

/// The raw key written into the estate's `manifest` table when a reindex is
/// owed. Written via `storage.row_store()` (the same PersistenceKit surface
/// `DrawerStore::set_meta` uses internally). Cleared only when a successful
/// rebuild completes — not by this function.
pub const REINDEX_MANIFEST_KEY: &str = "corpus_reindex_required";
