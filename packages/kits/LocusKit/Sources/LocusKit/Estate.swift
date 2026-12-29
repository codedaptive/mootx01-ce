import Foundation
import CryptoKit
import PersistenceKit

/// Top-level handle to a single GeniusLocus estate.
///
/// An `Estate` is the application's only connection point to a
/// GeniusLocus. It owns a `DrawerStore`, loads and validates the
/// manifest on open, and provides typed access to the manifest and
/// estate UUID.
///
/// The nine verb methods (`capture`, `recall`, `mutate`, `withdraw`,
/// `expunge`, `reanchor`, `learn`, `propose`, `associate`) are extension
/// methods in the Estate+*.swift extension files, built on the frame types
/// (`CaptureFrame`, `RecallFrame`, etc.), as are `open`, `create` and the
/// store pass-throughs. This body holds the stored state, the designated
/// init and the manifest and signing-identity surface.
///
/// Storage is injected. `Estate.open` and `Estate.create` take an
/// `any Storage` rather than a file path, matching the fleet
/// convention that a kit's source depends only on the PersistenceKit
/// protocol and never constructs a concrete backend itself. The
/// caller (an application, the MCP server, or a test) builds a
/// SQLiteStorage or an in-memory storage and hands it in.
///
/// Per GENIUSLOCUS_ARCHITECTURE_SPEC.md section 7.8.1.
public actor Estate {

    // MARK: - Bitmap layout compatibility

    /// The bitmap layout version this kit speaks. `Estate.open`
    /// refuses to open a database whose manifest carries a different
    /// value, throwing `EstateError.manifestMismatch(key:
    /// "bitmap_layout_version", ...)`. Bumped lock-step with any
    /// breaking change to a bitmap layout, see spec section 13.2.
    public static let expectedBitmapLayoutVersion: String = "v1.0"

    // MARK: - Private state

    /// The underlying store. Declared `internal` (not `private`) so
    /// that the `extension Estate` blocks in the Estate+*.swift extension
    /// files, separate files in the same module, can reach the verb call
    /// sites (`store.addDrawer`, `store.mutateAdjective`, etc.) per
    /// spec section 7.8.1. No caller outside `LocusKit` can reach it.
    internal let store: DrawerStore

    /// Per-container OR-reduction aggregates (spec section 11.5),
    /// maintained for recall pruning (section 7.9.4 step 1). Built
    /// alongside the store over the same storage; backfilled on open.
    internal let containerFP: ContainerFingerprintStore

    /// The estate's containment tree store. Wings and rooms
    /// are nodes; the capture verb resolves wing/room display names to
    /// node IDs through this store's create-on-demand resolution (§7).
    /// Public so GeniusLocusKit's SubstrateNodeTopologyProvider can
    /// share this store instead of constructing a redundant one.
    public let nodeStore: NodeStore

    /// Parsed UUID form of the manifest's `estate_uuid` row. Cached
    /// at init time because the value never changes for the lifetime
    /// of the file (the manifest's `estate_uuid` is set once at create
    /// time and treated as immutable per spec section 7.7).
    private let _estateUUID: UUID

    // MARK: - Test seam (fault injection)

    /// TEST-ONLY fault seam: when non-nil, the next `recall` forces the
    /// named internal read to fail, exercising the degraded-stage path
    /// without needing a genuinely-broken store. SINGLE-USE — `recall`
    /// reads and clears it so a subsequent recall behaves normally. Never
    /// set in production code; it has no production caller. Mirrors the
    /// GLK `_testForce*` seam pattern. It is gated by the `_test`-prefix
    /// convention and this documented contract, not by a build flag.
    var _testForceInternalReadError: RecallInternalRead?

    /// The signing identity validated at open time, or the reason it is unavailable.
    /// A mismatched key is never retained for signing.
    enum SigningIdentity: Sendable {
        case loaded(Curve25519.Signing.PrivateKey)
        case unavailable(IdentityKeyUnavailableReason)
    }

    private let signingIdentity: SigningIdentity

    // MARK: - Designated init

    /// Construct an Estate around an already-opened store and a
    /// manifest that has already been validated against the kit's
    /// expected `bitmap_layout_version`. Parses `manifest.estateUUID`
    /// into a Foundation UUID, throwing `manifestMismatch` if the
    /// stored value is not a valid UUID string. Internal so `open`
    /// (Estate+open.swift) and `create` (Estate+create.swift) can call it.
    init(store: DrawerStore,
         containerFP: ContainerFingerprintStore,
         nodeStore: NodeStore,
         manifest: ManifestValues,
         signingIdentity: SigningIdentity) throws {
        guard let uuid = UUID(uuidString: manifest.estateUUID) else {
            throw EstateError.manifestMismatch(
                key: ManifestKey.estateUUID.rawValue,
                found: manifest.estateUUID,
                expected: "<valid UUID string>"
            )
        }
        self.store = store
        self.containerFP = containerFP
        self.nodeStore = nodeStore
        self._estateUUID = uuid
        self.signingIdentity = signingIdentity
    }

    // MARK: - Manifest and identity

    /// Typed snapshot of the estate manifest.
    ///
    /// Re-reads from the backing store on each access so callers see
    /// any changes made via `setMeta`, such as `estate_name` updates
    /// after create. Callers that need a stable snapshot should bind the value:
    /// `let m = try await estate.manifest`.
    public var manifest: ManifestValues {
        get async throws { try await store.readManifest() }
    }

    /// The estate's stable UUID, parsed from the manifest at open
    /// time. Identical across all opens of the same database file,
    /// because estate identity is a property of the substrate, not the
    /// handle.
    public var estateUUID: UUID { _estateUUID }

    /// The Ed25519 private signing key validated against the manifest at open.
    /// The key is cached for this instance's lifetime; this call never contacts
    /// the identity key store.
    ///
    /// - Throws: `EstateError.identityKeyUnavailable(estateID:reason:)` when this
    ///   instance is non-federating (including create and frozen opens), the key
    ///   was absent, or its public half did not match the manifest at open time.
    public func signingKey() throws -> Curve25519.Signing.PrivateKey {
        switch signingIdentity {
        case .loaded(let key):
            return key
        case .unavailable(let reason):
            throw EstateError.identityKeyUnavailable(estateID: _estateUUID, reason: reason)
        }
    }
}
