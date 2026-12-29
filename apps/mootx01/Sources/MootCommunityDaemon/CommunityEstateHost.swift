// CommunityEstateHost.swift
// The community daemon's one estate opener, and the production EstateLifecycleAuthority behind the provider's readiness proof.
//
// The daemon's estate is the catalog's active record (see
// DECISION_INSTALL_TAKEOVER_2026-09-08 for where the catalog lives). The host
// opens that record once through GeniusLocusKit, the way `mootx01 serve` and
// aria-mcp open theirs: the shared at-rest posture decides the key, the
// catalog's current layout (new database) or prepare (existing) runs, the Corpus,
// VectorStore and encode queue are wired on one storage, the matrix tier is rebuilt,
// the manifest is refreshed. Every coordinator that needs the estate reaches
// it through this host: every coordinator takes the kit and the open handle.
// One open, one connection, one estate.
//
// DaemonProvider.activate() step 6 calls openEstate() on whatever
// EstateLifecycleAuthority it was composed with. This host does NOT acquire
// the ProviderLock — the provider's activate() already holds the lock.
//
// CORE-01: fail closed on every error. A missing key is NOT permission to
// open plaintext (the posture refuses a ciphertext file whose key is gone).
// A corrupt file is NOT a reason to re-initialise. An absent file is created
// only because the record names it: the catalog, not a path, is the authority.

import MootFactExtractorActivation
import Foundation
import MootDaemonProvider
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

/// Production `EstateLifecycleAuthority` for the Community edition daemon,
/// and the daemon's shared estate access.
///
/// ## Idempotency
/// `openEstate()` caches its result. Calling it twice on the same actor
/// instance returns the same proof without re-opening the file.
///
/// ## Fail-closed (CORE-01)
/// Every error from the posture, the storage backend or GeniusLocusKit
/// propagates to the caller. No fallback to plaintext. No "create fresh"
/// retry on a failed open.
public actor CommunityEstateHost: EstateLifecycleAuthority {

    // MARK: - Configuration

    /// The catalog record this host opens. A registered record is the
    /// machine's estate (Keychain key, Keychain identity, federation); a
    /// transient record is plaintext with its identity in memory.
    public let record: EstateRecord

    /// The kit the estate is open in. Coordinators that compose on
    /// GeniusLocusKit (Obsidian sync, transfer) share it.
    public let kit: GeniusLocusKit

    /// Owner identifier for the LocusKit `OwnerCredentials`. Must be non-empty
    /// (LocusKit enforces this) and stable across daemon restarts so the
    /// manifest's owner field is consistent.
    let ownerIdentifier: String

    /// Identity custody override. When given it is used for either record
    /// kind (a test observes the one key minted into it). When nil, the record
    /// kind decides: nil to the kit for a registered record, so the backend
    /// resolves the Keychain; an in-memory store for a transient record, so no
    /// test or proof host leaves Keychain residue.
    let identityKeyStore: (any EstateIdentityKeyStore)?

    /// Production supplies the support directory beside the active
    /// catalog; tests inject an isolated directory.
    let legacyApplicationSupportDirectory: URL?

    /// App-to-helper readiness handshake. Supplied only by the sandboxed
    /// nested helper. An unsandboxed resident has no inaccessible app-private
    /// source and therefore needs no marker.
    let legacyAppEstateReadiness: LegacyAppEstateReadiness?

    // MARK: - Actor-isolated state

    /// Cached result of the first successful `openEstate()` call.
    var cachedProof: EstateReadyProof?

    /// The open in flight, when one is. `openEstate()` suspends at several
    /// awaits and the actor is re-entrant at each of them, so a second caller
    /// arriving before `cachedProof` is set would otherwise start a second
    /// open of the same file. The second caller awaits this task instead and
    /// receives the same proof, or the same error. Cleared when the task
    /// settles, so a failed open can be retried by an explicit call.
    var opening: Task<EstateReadyProof, Error>?

    /// The open handle, kept until `closeEstate()`.
    var openHandle: EstateHandle?
    var openStorage: (any Storage)?

    // MARK: - Init

    /// - Parameters:
    ///   - record: The catalog record to open.
    ///   - kit: The GeniusLocusKit the estate is opened in.
    ///   - ownerIdentifier: Non-empty daemon service label for OwnerCredentials.
    ///   - identityKeyStore: Custody override for the estate identity. nil
    ///     follows the record kind: the Keychain for a registered record, an
    ///     in-memory store for a transient one.
    public init(
        record: EstateRecord,
        kit: GeniusLocusKit,
        ownerIdentifier: String,
        identityKeyStore: (any EstateIdentityKeyStore)? = nil,
        legacyApplicationSupportDirectory: URL? = nil,
        legacyAppEstateReadiness: LegacyAppEstateReadiness? = nil
    ) {
        self.record = record
        self.kit = kit
        self.ownerIdentifier = ownerIdentifier
        self.identityKeyStore = identityKeyStore
        self.legacyApplicationSupportDirectory = legacyApplicationSupportDirectory
        self.legacyAppEstateReadiness = legacyAppEstateReadiness
    }
}
