// `Provenance`: what the engine remembers about each hosted estate.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateKind;
use persistence_kit::storage::Storage;

use crate::admin_payloads::EstateBackendKind;

/// Per-estate provenance the engine remembers to drive lifecycle and the read
/// reflection.
pub(super) struct Provenance {
    pub(super) handle: EstateHandle,
    /// The same `Storage` Arc the estate's DrawerStore holds, retained so
    /// `backing_storage_is_caching` can inspect its resolved cache config and the
    /// test-only `backing_storage` can read through it.
    pub(super) storage: Arc<dyn Storage>,
    /// The composition kind requested at provision time, retained for the read
    /// badge (the coordinator does not expose the kind back across its boundary).
    pub(super) kind: EstateKind,
    /// The backend kind requested at provision time, retained for the read badge.
    pub(super) backend: EstateBackendKind,
    /// The estate display name, retained for the read badge (the coordinator's
    /// handle carries only the UUID).
    pub(super) estate_name: String,
}
