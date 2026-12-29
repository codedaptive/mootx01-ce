// EstateAdmin.swift
//
// The ADMIN-PLANE engine for moot-mgr: estate provisioning and lifecycle,
// driven through GeniusLocusKit.
//
// ========================== SECURITY BOUNDARY (ADMIN) ========================
// This engine performs the resident host's PRIVILEGED writes: it creates real
// MOOTs through the GLK substrate (manifest + write-gate + audit + clock — never
// a side-door SQLite file, per MOOT_MGR_SPEC §16, Provision)
// and drives their lifecycle (quiesce, drain). moot-mgr does not remove estates
// (R-13, MOOT_MGR_SPEC §16, Estate removal); see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md).
//
// The unauthenticated read surface reaches this engine through `payload()` only,
// which is read-only: it snapshots the hosted estates for GET /api/estates. The
// mutating methods (`provision`, `quiesce`, `drain`) are reached only through the
// admin verb cases in `HTTPReadAPI.applyControl`, which BOTH gated surfaces
// dispatch through:
//   * the UDS control channel (ControlChannel, socket 0600 — OS authenticates by
//     the connecting process's uid via the file-permission bits), and
//   * the token-gated HTTP control path (`handleControl`: constant-time Bearer
//     token, reached only after the request gate in `HTTPReadAPI.serve(_:)` has
//     refused a bad Host, Origin or truncated body; a head with a non-token
//     header name never reaches it). `applyControl`
// reaches this engine only AFTER that gate has admitted the caller. (See HTTPReadAPI.swift's SECURITY BOUNDARY block.)
// ===========================================================================
//
// Determinism: `provision(_:now:)` takes the creation instant as a parameter and
// passes it to GLK, which stamps the manifest timestamps with it. The engine holds no
// clock. The GLK telemetry emitters stamp their own ts inside the kit.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

// MARK: - EstateAdmin

/// The admin-plane engine: owns a `GeniusLocusKit`, provisions estates, drives
/// their lifecycle (quiesce, drain), and reflects their mount state back for the
/// read plane.
///
/// One instance per resident host, owned by `ResidentHost` and reached only via
/// the gated control surface. Actor-isolated so the GLK registry and the per-
/// estate provenance map are serialized.
public actor EstateAdmin {

    /// The composition layer the engine drives. Each provisioned estate is one
    /// open estate in this kit's registry.
    let kit: GeniusLocusKit

    /// Per-estate provenance the engine must remember to drive lifecycle and the
    /// read reflection: the GLK handle, the same backing storage passed to the kit,
    /// and the requested backend kind (for the read badge). Internal seams expose
    /// the handle and storage so tests can verify their shared cache wiring.
    /// Keyed by estate UUID string so a lifecycle verb can resolve a request by id.
    struct Provenance {
        let handle: EstateHandle
        let storage: any Storage
        let backend: EstateBackendKind
        /// The composition kind requested at provision time, retained for the read
        /// badge. GLK persists the kind in the manifest's kind-prefixed framework
        /// profile, but `GeniusLocusKit.estate(for:)` is internal to GeniusLocusKit,
        /// so the engine keeps the kind here rather than reading it back across the
        /// kit boundary.
        let kind: EstateKind
    }
    var hosted: [String: Provenance] = [:]

    /// Directory in which SQLite-backed admin estates are created, each as the database
    /// file `<estatesDirectory>/<uuid>.sqlite` (plus `-wal`, `-shm` while it is open). InMemory estates ignore this. The host points
    /// it at a data dir beside the stats store; tests point it at a scratch dir.
    let estatesDirectory: URL

    /// Cache configuration applied to every estate this engine provisions.
    /// Resolved once at init from the environment so the live resident host runs
    /// the hot cache (the `CachingRowStore` LRU tier) ON by default, while a test
    /// or operator can override it. Threaded into every `EstateConfiguration`
    /// built by `makeStorage` for both the
    /// SQLite and InMemory backends — `SQLiteStorage.init` decodes
    /// `cacheConfig.enabled` to wrap the bare row store in `CachingRowStore`.
    let cacheConfig: EstateCacheConfig

    /// Where a new SQLite estate's at-rest posture is read from, resolved at each
    /// create. InMemory estates never consult it.
    let postureSource: NewEstatePostureSource

    /// Custody of the estates directory's one key.
    let custody: EstateKeyCustody

    /// Key-material lifetime passed to GLK when provisioning estates.
    /// Internal so tests can verify initializer selection without touching a Keychain.
    let lifetime: EstateLifetime

    let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager.EstateAdmin")

    /// Create an admin engine with an explicit key-material lifetime.
    ///
    /// - Parameters:
    ///   - lifetime: Tests pass `.ephemeral` so no identity key reaches a Keychain
    ///     (R-326). Production passes `.durable` through the public initializer.
    ///   - keyStore: Tests pass an in-memory store factory for database keys
    ///     (R-326, S-350). Production uses the Keychain.
    init(
        estatesDirectory: URL,
        cacheConfig: EstateCacheConfig = EstateAdmin.resolveCacheConfig(),
        postureSource: NewEstatePostureSource,
        keychainService: String,
        lifetime: EstateLifetime = .durable,
        keyStore: @escaping EstateKeyCustody.KeyStoreFactory = EstateKeyCustody.keychainStore
    ) {
        self.kit = GeniusLocusKit()
        self.estatesDirectory = estatesDirectory
        self.cacheConfig = cacheConfig
        self.postureSource = postureSource
        self.custody = EstateKeyCustody(
            service: keychainService, directory: estatesDirectory, makeStore: keyStore)
        self.lifetime = lifetime
    }
}
