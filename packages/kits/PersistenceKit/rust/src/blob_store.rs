//! BlobStore trait.
//!
//! REPLICATION NOTE:
//!   `list_keys()` is required by the full-snapshot replication primitive to
//!   enumerate all stored blob keys before copying them. Without it the
//!   replication layer has no way to discover keys without knowing them in
//!   advance, so the method is part of the core trait.

mod blob_key;
mod blob_store;

pub use blob_key::BlobKey;
pub use blob_store::BlobStore;
