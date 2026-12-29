// estate_admin.rs — the ADMIN-PLANE engine for moot-mgr. Estate provisioning and
// lifecycle, driven through GeniusLocusKit's EstateCoordinator.
//
// ========================== SECURITY BOUNDARY (ADMIN) ========================
// This engine performs the resident host's PRIVILEGED writes: it creates real
// MOOTs through the GLK substrate (manifest + write-gate + audit + clock — never
// a side-door SQLite file; MOOT_MGR_SPEC §16, Provision) and drives their
// lifecycle (quiesce, drain). It does
// not remove estates (R-13 (MOOT_MGR_SPEC §16, Estate removal)); see BUG-16
// (docs/reference/MOOT_MGR_INTERFACE.md). The mutating verbs are reached only
// through the admin verb cases in `HttpReadApi::apply_control`, which BOTH gated
// surfaces dispatch through: the UDS control channel (socket 0600) and the
// token+Origin HTTP control path. `apply_control` reaches this engine only AFTER
// the gate has admitted the caller.
//
// The unauthenticated read surface also holds this engine, but only to read a
// snapshot: `GET /api/estates` calls `EstateAdmin::payload()`, which is read-only
// and returns just `{estateUUID, estateName, kind, backend, mountState}` per
// estate (`admin_payloads::EstateAdminEntry`). That route calls no other method
// on this engine.
// ===========================================================================
//
// ── Cache-on default and provision-with-corpus ───────────────────────────────
//
// Cache-on default: `resolve_cache_config` reads MOOTX01_ESTATE_CACHE / _BYTES and
//   otherwise returns the cache-ON default. The resolved config is threaded into
//   every `EstateConfiguration` the engine builds, so the backing storage wraps the
//   `CachingRowStore` LRU tier.
//
// Provision, not open: `coord.provision(...)` wires and registers a Corpus for the
//   admin plane. This engine does not use `open`. GLK's provision takes a
//   `NewEstateDatabase` token, minted from the same storage (InMemory) or path (SQLite)
//   before the drawer store opens on it, because the first store open writes tables and
//   a database read after that can no longer be told apart from an initialized one. A
//   source that is not new is refused before anything writes to it.
//
// New SQLite estates and the estates directory's key: a new SQLite estate takes the
//   encryption setting of the catalog record named `default`, not the active estate's (S-222;
//   `NewEstatePostureSource`, read at each create; see `new_estate_posture`). Encrypted posture obtains `<estates-dir>/db.key` through
//   `obtain_directory_key` (creating the first key when nothing is there) and gives the
//   key to the estate's `EstateConfiguration`, so the new file is ciphertext. Plaintext
//   posture creates a plaintext file, and refuses when a key is in place. The posture and
//   the key come first; the estates directory and the file are created only after them, so
//   a refusal never creates the estate file or its manifest. The key step's custody writes
//   are made by EstateEncryption and are not atomic, so a failed or raced one can leave a key
//   file (see `AdminError::EstateKeyUnavailable`). InMemory estates read neither.
//
// Determinism: the engine reads no clock. `provision` takes the caller's `now`
// (epoch seconds) as a parameter and passes it to `make_storage`, which stamps the new
// estate's manifest timestamps and seeds the estate clock with it.

use std::collections::HashMap;

use genius_locus_kit::{EstateCoordinator, EstateLifetime};
use persistence_kit::cache_config::EstateCacheConfig;
use persistence_kit::InstallKeyBackup;

use crate::new_estate_posture::NewEstatePostureSource;

// The engine's pieces: `AdminError` and its rendering, the constructors, the verbs
// (provision, quiesce and drain), the read reflection, the storage and key steps a create
// runs, and the helpers they share. `EstateAdmin` itself stays in this file.
mod admin_error;
mod admin_error_detail;
mod construction;
// `glk_error_reason`: the reason text a verb result carries for a GLK error.
mod glk_error_reason;
#[cfg(test)]
mod glk_error_reason_tests;
mod lifecycle;
mod make_storage;
mod new_database;
mod new_estate_key;
mod provenance;
mod provision;
mod raw_values;
mod reflection;
#[cfg(test)]
mod test_seams;
#[cfg(any(test, feature = "test-support"))]
mod test_support;
#[cfg(test)]
mod tests;

pub use admin_error::AdminError;
use glk_error_reason::glk_error_reason;
use provenance::Provenance;

/// The admin-plane engine: owns a `GeniusLocusKit` coordinator, provisions
/// estates, runs quiesce/drain, and reflects mount state back for the read plane.
/// One instance per resident host. The host serializes access, holding the engine
/// behind its own lock; the coordinator is not internally synchronized here.
pub struct EstateAdmin {
    /// The composition layer the engine drives. Each provisioned estate is one
    /// open estate in this coordinator's registry.
    coordinator: EstateCoordinator,
    /// Per-estate provenance, keyed by estate UUID string so a lifecycle verb
    /// can resolve a request by id.
    hosted: HashMap<String, Provenance>,
    /// Directory under which SQLite-backed admin estates are created (one file
    /// per estate). InMemory estates ignore it.
    estates_directory: String,
    /// Cache configuration applied to every estate this engine provisions.
    /// Resolved once at construction so the live resident host runs
    /// the hot cache ON by default; a test or operator can override it. Threaded
    /// into every `EstateConfiguration` the engine builds.
    cache_config: EstateCacheConfig,
    /// Lifetime passed to the coordinator when provisioning an estate.
    lifetime: EstateLifetime,
    /// Where a new SQLite estate reads its encryption posture from, at each create.
    /// `NewEstatePostureSource::Encrypted` unless the host or a test names another.
    posture_source: NewEstatePostureSource,
    /// Where the estates directory key's backup record lives. `None` means the product
    /// location, `InstallKeyBackup::platform_default()`, resolved only when an encrypted
    /// create needs it, so an engine that never creates an encrypted SQLite estate never
    /// touches the user's home. A bare engine names a folder beside the estates directory.
    install_key_backup: Option<InstallKeyBackup>,
}
