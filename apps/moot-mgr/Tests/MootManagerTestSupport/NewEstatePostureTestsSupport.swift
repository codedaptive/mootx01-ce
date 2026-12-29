// NewEstatePostureTestsSupport.swift
//
// Fixtures the integration target's new-estate posture suites use. Each test runs on
// its own scratch fixture with in-memory database-key custody.

#if canImport(Security)
import Foundation
@testable import MootManager
@_spi(Testing) import GeniusLocusKit
import PersistenceKitSQLiteTestSupport

/// Five bytes planted as the key item. A stored estate key is 32 bytes, so the
/// store refuses to read this item. A refused create or start must leave it in place.
let malformedKeyBytes = Data([0x01, 0x02, 0x03, 0x04, 0x05])

let malformedItemReason = "keychain: stored key is malformed (wrong length)"

/// The creation stamp written into every manifest these tests make.
let fixtureCreated = "2026-10-28T00:00:00Z"

/// The paths and key custody one test runs against.
///
/// `scratch` holds the configuration directory (the catalog and the stats store).
/// `estates` is beneath it. `items` holds this test's database-key custody.
struct PostureFixture: Sendable {
    let scratch: URL
    let estates: URL
    let service: String
    let items: InMemoryDatabaseKeyStore.Items

    /// The key store for this fixture's estates directory, under its own service. Its
    /// account is the one custody derives, from the directory with links resolved.
    var store: InMemoryDatabaseKeyStore {
        InMemoryDatabaseKeyStore(
            service: service, estateURL: EstateKeyCustody.keyDirectory(for: estates), items: items)
    }
}

/// Runs `body` on a fresh fixture and removes its scratch directory on return.
func withPostureFixture(_ body: (PostureFixture) async throws -> Void) async throws {
    let scratch = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-posture-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
    // The estates directory is not created here. A refused create must leave it
    // absent, and the gates check that.
    let fixture = PostureFixture(
        scratch: scratch,
        estates: scratch.appendingPathComponent("estates", isDirectory: true),
        service: testEstateKeyService(for: scratch),
        items: InMemoryDatabaseKeyStore.Items())
    defer {
        try? FileManager.default.removeItem(at: scratch)
    }
    try await body(fixture)
}

/// Writes the default estate's catalog under the scoped configuration directory.
/// `EstateCatalog.create()` makes one record, named `default`, which is therefore
/// also the active record; a catalog already there is loaded as it is. When
/// `encryption` is given, the active record's estate.json, which here is the
/// `default` record's, is written through the kit's own writer.
@discardableResult
func writeDefaultCatalog(encryption: EstateManifest.Encryption?) throws -> EstateCatalog {
    let catalog = try EstateCatalog.create()
    if let encryption {
        try EstateCatalog.writeManifest(
            EstateManifest(
                name: catalog.active.name,
                schemaVersion: GeniusLocusKitSchema.version,
                formatVersion: .current,
                encryption: encryption,
                created: fixtureCreated),
            to: catalog.active)
    }
    return catalog
}
#endif
