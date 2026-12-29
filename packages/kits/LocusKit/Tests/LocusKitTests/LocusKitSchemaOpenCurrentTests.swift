import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

@Suite struct LocusKitSchemaOpenCurrentTests {
    @Test(arguments: [
        (0, true, false, ["version LocusKit", "hasNoTables", "open LocusKit 25 0"], Optional(true)),
        (0, false, false, ["version LocusKit", "hasNoTables"], nil),
        (10, false, false, ["version LocusKit"], nil),
        (19, false, false, ["version LocusKit"], nil),
        (24, false, false, ["version LocusKit"], nil),
        (25, false, false, ["version LocusKit", "open LocusKit 25 0"], false),
        (25, false, true, ["version LocusKit", "openExisting LocusKit 25 0"], false),
        (19, false, true, ["version LocusKit"], nil),
        (0, true, true, ["version LocusKit"], nil)
    ])
    func openCurrent(version: Int, empty: Bool, frozen: Bool, calls: [String], expectedCreation: Bool?) async throws {
        let storage = ScriptedStorage(version: version, empty: empty)
        do {
            let created = try await LocusKitSchema.openCurrent(storage, frozen: frozen)
            #expect(created == expectedCreation)
        } catch LocusKitError.migrationRequired(let stored, let required) {
            #expect(expectedCreation == nil)
            #expect(stored == version)
            #expect(required == 25)
        }
        #expect(storage.calls == calls)
    }

    @Test(arguments: ["drawer", "drawerFrozen", "fingerprint", "bundle", "lax", "accepted", "refresh", "projection", "sensitivity", "inbound"])
    func oldStoresAreRefusedByOpenPaths(path: String) async throws {
        let storage = ScriptedStorage(version: 19)
        let now = Date(timeIntervalSince1970: 0)
        do {
            switch path {
            case "drawer": _ = try await DrawerStore(storage: storage, now: now)
            case "drawerFrozen": _ = try await DrawerStore(storage: storage, frozen: true, now: now)
            case "fingerprint": _ = try await ContainerFingerprintStore(storage: storage)
            case "bundle": _ = try await NodeBundleStore(storage: storage)
            case "lax": _ = try await LaxFactRegrade.backfill(storage: storage, now: now)
            case "accepted": _ = try await AcceptedFactRegrade.backfill(storage: storage, now: now)
            case "refresh": _ = try await DrawerFingerprintRefresh.backfill(storage: storage)
            case "projection": _ = try await KGFactSearchProjectionBackfill.run(storage: storage,
                buildProjection: { _, _, _ in "projection" }, projectionVersion: "1", now: now)
            case "sensitivity": _ = try await DrawerStore(storage: SensitivityFilteredStorage(
                wrapping: storage, now: { now }), now: now)
            case "inbound": _ = try await DrawerStore(storage: InboundSyncStorage(
                wrapping: storage, now: { now }), now: now)
            default: Issue.record("unexpected test path")
            }
            Issue.record("older store was accepted")
        } catch LocusKitError.migrationRequired(let stored, let required) {
            #expect(stored == 19)
            #expect(required == 25)
        }
        #expect(storage.calls == ["version LocusKit"])
    }

    @Test func currentDrawerStoreDoesNotProbeForTables() async throws {
        let storage = StorageWrapperForwardingTests.RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await storage.open(schema: LocusKitSchema.schema)
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        #expect(!storage.calls.contains("hasNoTables"))
    }

    @Test func currentDeclarationAndRefusalText() {
        #expect(LocusKitSchema.schema.version == 25)
        #expect(LocusKitSchema.schema.migrations.isEmpty)
        #expect(String(describing: LocusKitError.migrationRequired(stored: 19, required: 25)) ==
            "LocusKit schema 19 is older than the current 25; run mootx01 upgrade")
    }
}
