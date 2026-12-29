//! Estate handle.
//!
//! Top-level handle to a single GeniusLocus estate. An `Estate` is the
//! application's only connection point to a GeniusLocus. It owns a
//! `DrawerStore` trait object; the concrete stores are `InMemoryDrawerStore`,
//! `SqliteDrawerStore` and `PostgresDrawerStore`. It validates the manifest
//! on open, and provides typed access to the manifest and estate UUID.
//!
//! The nine verb methods (`capture`, `recall`, `mutate_at`, `withdraw`,
//! `expunge`, `reanchor_at`, `learn`, `propose`, `associate`) live in the
//! files under `estate_verbs/` as inherent methods on `Estate`. The audit / history
//! methods (`audit_trail`, `bitmap_state`) live in `estate_audit.rs`.
//!
//! Per `GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` §7.8.1.

mod accessors;
mod create;
mod estate_debug;
mod expected_bitmap_layout_version;
mod from_manifest;
mod identity_posture;
mod identity_posture_debug;
mod open;
#[cfg(any(test, feature = "test-seams"))]
mod recall_internal_read;
#[cfg(any(test, feature = "test-seams"))]
mod test_seams;

pub use expected_bitmap_layout_version::EXPECTED_BITMAP_LAYOUT_VERSION;
pub use identity_posture::IdentityPosture;
#[cfg(any(test, feature = "test-seams"))]
pub use recall_internal_read::RecallInternalRead;

use crate::drawer_store::DrawerStore;
use crate::estate_types::IdentityKeyUnavailableReason;
use crate::node_store::NodeStore;
use ed25519_dalek::SigningKey;
use std::sync::Arc;
use uuid::Uuid;

// MARK: - Estate

/// Top-level handle to a single estate.
///
/// Cloneable because the contained store is an `Arc`; clones share the
/// same underlying backend. The estate is `Send + Sync` so it crosses
/// thread boundaries without further wrapping. Serialising mutation is
/// left to the concrete `DrawerStore` impl.
#[derive(Clone)]
pub struct Estate {
    // (manual Debug impl in `estate/estate_debug.rs`; we cannot derive because
    // `Arc<dyn DrawerStore>` carries no Debug bound by design — adding
    // one to the trait would force every concrete store to print its
    // internals through any indirect log surface.)
    /// The underlying store, held as `Arc<dyn DrawerStore>` so the estate is
    /// cheap to clone. The caller that constructs the store picks the concrete
    /// impl. `pub(crate)`: `estate_verbs/` and `estate_audit.rs` reach the
    /// store; external callers do not.
    pub(crate) store: Arc<dyn DrawerStore>,

    /// The estate's containment tree store. Wings and rooms
    /// are nodes; the capture verb resolves wing/room display names to
    /// node IDs through this store's create-on-demand resolution (§7).
    /// Wrapped in Arc so Estate remains Clone.
    pub(crate) node_store: Option<Arc<NodeStore>>,

    /// Frozen opens rebuild pruning aggregates only in private memory.
    pub(crate) frozen_fingerprints: Option<Arc<crate::container_fingerprint_store::ContainerFingerprintStore>>,

    /// Parsed UUID form of the manifest's `estate_uuid` row. Cached at
    /// init time because the value never changes for the lifetime of
    /// the backing store (the manifest's `estate_uuid` is set once at
    /// create time and treated as immutable per spec §7.7).
    estate_uuid: Uuid,

    /// Validated once at open; private keys remain ZeroizeOnDrop SigningKeys.
    /// Not included in Debug, and never written to the manifest.
    signing_identity: Result<SigningKey, IdentityKeyUnavailableReason>,

    /// TEST-ONLY single-use fault seam for `recall` internal reads.
    /// Encoded as an `AtomicU8` (a `RecallInternalRead` discriminant, or
    /// `0` for "no fault") so `recall(&self, ...)` can consume it through
    /// a shared reference and clear it for the next call without needing
    /// `&mut self`. `AtomicU8` keeps `Estate: Send + Sync`. Compiled out
    /// entirely unless the `test-seams` feature (or a test build) is
    /// active — zero production footprint. Spec § 7.8.1 fault path.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_internal_read_error: std::sync::Arc<std::sync::atomic::AtomicU8>,

    /// TEST-ONLY single-use fault seam for `seal_expunge_orphan_audit`.
    /// When `true`, the next call to `seal_expunge_orphan_audit` returns
    /// `LocusKitError::InvalidContent("forced orphan-seal failure")` and
    /// clears the flag. This drives the double-failure path in GLK's
    /// `expunge` coordinator: step-2 vector delete fails AND the orphan
    /// audit cannot be recorded. Used to verify the coordinator folds
    /// both failure reasons into the returned error without swallowing
    /// the seal error. Wrapped in `Arc<AtomicBool>` so `Estate: Clone`
    /// is preserved — clones share the same seam instance. Compiled out
    /// in production builds.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) test_force_orphan_seal_error: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests;
