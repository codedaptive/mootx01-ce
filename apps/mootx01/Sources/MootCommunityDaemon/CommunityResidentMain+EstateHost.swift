// CommunityResidentMain+EstateHost.swift
// The daemon state directory and the estate host built over the catalog's active record (macOS with Security only).

import Foundation
import AriaResident
import AriaMCP
import MootDaemonProvider
import MootProductIdentity
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
#if canImport(Security)
import Security
#endif

#if canImport(Security)
extension CommunityResidentMain {
    /// The daemon's state directory: `<configuration directory>/community-daemon`,
    /// beside `estatecatalog.json`. Sidecar JSON files (capture ledger, review
    /// state, Obsidian authorization and state, LAN state, estate metadata and
    /// operation state) and the manager lane's `manager-lane-verifier.json` live
    /// here; the estate lives where its catalog record says.
    static var daemonStateDirectory: URL {
        EstateCatalog.configurationDirectory.appendingPathComponent(MootProductIdentity.Storage.communityDaemonFolder, isDirectory: true)
    }

    /// Build the CommunityEstateHost over the catalog's active record.
    ///
    /// The catalog, not a path, is the authority: `EstateCatalog.open` finds
    /// (or on first run creates) the family's catalog in the configuration
    /// directory and its active record is the daemon's estate. The record is
    /// registered, so the host creates it encrypted under the estate key
    /// service and shared access group every other opener on this machine
    /// reads, loads the EXISTING key on reopen and fails closed when that key
    /// is missing rather than minting a wrong one. The owner identifier is the
    /// signed team identifier. Called before DaemonProvider.activate, whose
    /// step 6 opens the estate through this host under the provider lock.
    static func buildEstateHost() throws -> CommunityEstateHost {
        // Route through the shared funnel: adopt (no-op on Apple), then open. It is the
        // one path regardless of which command opens the catalog first.
        let record = try EstateOpen.catalog(selecting: nil).active
        let ownerIdentifier: String
        if let identity = try? SecCodeEntitlementReadback().processIdentity() {
            ownerIdentifier = identity.teamIdentifier ?? "unknown"
        } else {
            ownerIdentifier = "unknown"
        }
        // The legacy app-layout source is a sibling of the catalog's product
        // directory inside this process family's reachable Application Support.
        // On the direct Community resident this is ~/Library/Application Support;
        // on the bundled sandboxed helper it is the shared App Group support
        // directory. The app's old PRIVATE container is intentionally outside
        // the helper's sandbox.
        let familyApplicationSupport = EstateCatalog.configurationDirectory
            .deletingLastPathComponent()
        // Only the sandboxed nested helper has an app-private source it cannot
        // inspect. A direct/standalone resident does not require an app marker.
        let readiness: LegacyAppEstateReadiness? =
            ProcessInfo.processInfo.environment["APP_SANDBOX_CONTAINER_ID"] == nil
            ? nil
            : LegacyAppEstateReadiness(
                configurationDirectory: EstateCatalog.configurationDirectory
            )
        return CommunityEstateHost(
            record: record,
            kit: GeniusLocusKit(),
            ownerIdentifier: ownerIdentifier,
            legacyApplicationSupportDirectory: familyApplicationSupport,
            legacyAppEstateReadiness: readiness
        )
    }
}
#endif
