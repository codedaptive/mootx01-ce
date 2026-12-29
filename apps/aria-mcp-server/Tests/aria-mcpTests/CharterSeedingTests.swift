import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
@testable import aria_mcp

/// An error whose description is fixed text, so a test controls exactly what
/// `String(describing:)` yields for it. The text stands in for a driver message
/// that echoes a PostgreSQL connection string, password included.
private struct SeedingTestError: Error, CustomStringConvertible {
    let description: String
}

/// The transient and frozen gates and the failure warning use a handle whose estate
/// was never opened: an attempted seed emits an `estateNotOpen` warning. The
/// registered test opens an in-memory estate to count its charter drawers. The
/// success path uses the `seed:` overload, and redaction tests also check warnings
/// built directly from controlled errors.
@Suite("aria-mcp charter seeding")
struct CharterSeedingTests {
    private static let testOwner = OwnerCredentials(ownerIdentifier: "charter-seeding-tests")
    private static let testNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// A PostgreSQL connection string with a password; it must never reach the seeding warning.
    private static let connectionString = "postgresql://aria:hunter2@db.example:5432/moot"

    /// A handle whose estate has never been opened in the kit.
    private func unopenedHandle() throws -> EstateHandle {
        try EstateHandle(manifest: ManifestValues(
            manifestVersion: "1", schemaVersion: "1", estateUUID: UUID().uuidString,
            estateName: "test", ownerIdentifier: "test", latticeCitation: "test",
            frameworkProfile: "test", frameworkProfileDefinition: "{}",
            zoomWindowLow: 0, zoomWindowHigh: 1, accessPosture: 0,
            provenanceDefaults: 0, activeStorageMode: 0, tablesPresent: "",
            createdAt: Self.testNow, lastModified: Self.testNow,
            bitmapLayoutVersion: "1", provenanceBitmapVersion: "1",
            federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil))
    }

    /// Open a fresh in-memory estate and return its kit and handle.
    private func freshEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        let handle = try await kit.open(
            storage: storage,
            owner: Self.testOwner,
            now: Self.testNow
        )
        return (kit, handle)
    }

    /// Count drawers whose parent room is `AI_Charter_Hint`.
    private func charterDrawerCount(
        kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> Int {
        let all = try await kit.allDrawers(in: handle)
        let names = try await kit.resolveNodeNames(handle, parentNodeIds: all.map(\.parentNodeId))
        return all.filter { names[$0.parentNodeId]?.room == LocusKit.hintRoom }.count
    }

    /// A registered opening seeds exactly seven charter drawers, one per default
    /// wing, in the `AI_Charter_Hint` room. Disabling the seeding call makes this red.
    // slow: end-to-end product validation: the server's opening path writes the seven AI_Charter_Hint rows into a real estate, and nothing else covers where they are placed
    @Test func registeredOpeningSeedsSevenCharterDrawers() async throws {
        let (kit, handle) = try await freshEstate()
        await AriaMCPMain.seedChartersIfRegistered(
            kit: kit, handle: handle, registered: true, frozen: false, redactedSecret: nil, now: Self.testNow, warn: { _ in })
        let count = try await charterDrawerCount(kit: kit, handle: handle)
        #expect(count == 7,
                "registered opening must seed exactly 7 charter drawers, got \(count)")
    }

    /// A transient opening does not attempt seeding.
    @Test func transientOpeningSeedsNoCharterDrawers() async throws {
        let kit = GeniusLocusKit()
        let handle = try unopenedHandle()
        var lines: [String] = []
        await AriaMCPMain.seedChartersIfRegistered(
            kit: kit, handle: handle, registered: false, frozen: false,
            redactedSecret: nil, now: Self.testNow, warn: { lines.append($0) })
        #expect(lines.isEmpty)
    }

    /// A frozen registered opening does not attempt seeding.
    @Test func frozenRegisteredOpeningSeedsNoCharterDrawers() async throws {
        let kit = GeniusLocusKit()
        let handle = try unopenedHandle()
        var lines: [String] = []
        await AriaMCPMain.seedChartersIfRegistered(
            kit: kit, handle: handle, registered: true, frozen: true,
            redactedSecret: nil, now: Self.testNow, warn: { lines.append($0) })
        #expect(lines.isEmpty)
    }

    /// The connection string is never echoed in the seeding warning; the secret becomes [REDACTED].
    @Test func seedingWarningRedactsTheConnectionString() {
        let error = SeedingTestError(
            description: "connection to \(Self.connectionString) failed")
        let warning = AriaMCPMain.charterSeedingWarning(
            for: error, redactedSecret: Self.connectionString)
        #expect(!warning.contains("hunter2"),
                "seeding warning must not contain the password from the connection string")
        #expect(warning.contains("[REDACTED]"),
                "seeding warning must mark the replaced connection string as [REDACTED]")
        #expect(warning == "ARIA_MCP warning: default wing seeding failed: connection to [REDACTED] failed — continuing",
                "seeding warning must be the shipped line with only the connection string replaced")
    }

    /// With no secret (nil or empty) the seeding warning carries the error text unchanged.
    @Test func seedingWarningWithoutASecretIsUnchanged() {
        let error = SeedingTestError(
            description: "connection to \(Self.connectionString) failed")
        let expected = "ARIA_MCP warning: default wing seeding failed: connection to \(Self.connectionString) failed — continuing"
        #expect(AriaMCPMain.charterSeedingWarning(for: error, redactedSecret: nil) == expected,
                "a nil redactedSecret must leave the seeding warning unchanged")
        #expect(AriaMCPMain.charterSeedingWarning(for: error, redactedSecret: "") == expected,
                "an empty redactedSecret must leave the seeding warning unchanged")
    }

    /// The wiring: a seeding failure that echoes the password reaches the
    /// warning sink redacted. The estate was never opened in the kit, so
    /// `seedDefaultWings` throws `estateNotOpen`, whose text names the estate
    /// UUID; that UUID is the password of the connection string handed in as
    /// `redactedSecret`. Logging the raw error in the catch, or dropping
    /// `redactedSecret` there, puts the password in the emitted line.
    @Test func seedingFailureWarningRedactsThePassword() async throws {
        let kit = GeniusLocusKit()
        let handle = try unopenedHandle()
        let password = handle.estateUUID.uuidString
        let secret = "postgresql://aria:\(password)@db.example:5432/moot"
        var lines: [String] = []
        await AriaMCPMain.seedChartersIfRegistered(
            kit: kit, handle: handle, registered: true, frozen: false,
            redactedSecret: secret, now: Self.testNow, warn: { lines.append($0) })
        #expect(lines.count == 1, "a failed seeding must emit exactly one warning, got \(lines)")
        let warning = lines.first ?? ""
        #expect(!warning.contains(password),
                "the seeding warning must not contain the password")
        #expect(warning.contains("[REDACTED]"),
                "the seeding warning must mark the password as [REDACTED]")
        #expect(warning == "ARIA_MCP warning: default wing seeding failed: estate [REDACTED] is not open in this kit — continuing",
                "the seeding warning must be the shipped line with only the password replaced")
    }

    /// A successful seeding emits no warning.
    @Test func successfulSeedingEmitsNoWarning() async throws {
        var calls = 0
        var lines: [String] = []
        await AriaMCPMain.seedChartersIfRegistered(
            registered: true, frozen: false, redactedSecret: Self.connectionString,
            warn: { lines.append($0) }, seed: { calls += 1 })
        #expect(calls == 1, "a registered writable opening must seed exactly once")
        #expect(lines.isEmpty, "a successful seeding must emit no warning, got \(lines)")
    }

    @Test func seedingWarningRedactsEveryOccurrence() {
        let error = SeedingTestError(
            description: "connection to \(Self.connectionString) failed; retry \(Self.connectionString)")
        let text = AriaMCPMain.charterSeedingWarning(for: error, redactedSecret: Self.connectionString)
        #expect(text == "ARIA_MCP warning: default wing seeding failed: connection to [REDACTED] failed; retry [REDACTED] — continuing")
        #expect(!text.contains("hunter2"))
    }
}
