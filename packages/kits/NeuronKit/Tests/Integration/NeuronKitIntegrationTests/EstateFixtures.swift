// Shared estate fixtures for the NeuronKit integration tests.
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import NeuronKit
import Testing
@testable import GeniusLocusKit

/// Returns a SQLite-backed GLK estate under `root`, reopened with its substores wired, holding 25 captured and
/// structurally indexed drawers with a basis retrain owed; plus the `now` used to build it.
func makeRetrainOwedEstate(root: URL) async throws -> (GeniusLocusKit, EstateHandle, Date) {
    let url = root.appendingPathComponent("estate.sqlite")
    let token = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
    let owner = OwnerCredentials(ownerIdentifier: "alpha-retrain-claim")
    let now = Date()
    let initial = GeniusLocusKit()
    let initialHandle = try await initial.provision(
        newDatabase: token, storage: storage, owner: owner,
        params: EstateProvisionParams(estateName: "ALPHA claim", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: now)
    try await initial.close(initialHandle)

    let reopened = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
    let kit = GeniusLocusKit()
    let handle = try await kit.open(storage: reopened, owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
    try await kit.wireGLKSubstores(for: handle, backingStorage: reopened, now: now)
    let frames = (0..<25).map { i in
        CaptureFrame(content: "orchard passage \(i) harbor tide lantern", channel: .typed,
            room: "growth", latticeAnchor: .udc("000"), addedBy: "alpha-claim",
            embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
    }
    let drawers = try await kit.captureBatch(handle, frames, now: now)
    let corpus = try #require(await kit.corpusKits[handle])
    for drawer in drawers {
        try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
    }
    try #require(try await kit.basisRetrainOwed(for: handle))
    return (kit, handle, now)
}

/// Reopens the estate that `makeRetrainOwedEstate(root:)` built under `root`, on `kit` (after its first handle was
/// closed), with substores wired; returns the fresh handle.
func reopenRetrainEstate(root: URL, kit: GeniusLocusKit, now: Date) async throws -> EstateHandle {
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: root.appendingPathComponent("estate.sqlite")),
        encryptionConfig: .plaintext))
    let handle = try await kit.open(storage: storage, owner: OwnerCredentials(ownerIdentifier: "alpha-retrain-claim"),
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
    try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
    return handle
}

actor SnapshotLog {
    private(set) var records: [(Data, String)] = []
    func append(_ data: Data, _ fingerprint: String) { records.append((data, fingerprint)) }
}

struct SnapshotEstate {
    let estate: LocusKit.Estate
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let drawers: [Drawer]
    let storage: InMemoryStorage
    let now: Date

    static func make() async throws -> SnapshotEstate {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "topology-containment")
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let rows: [(String, String, AdjectiveSensitivity, String)] = [
            ("first apple", "Alpha", .normal, "Orchard"), ("second pear", "Beta", .normal, "Orchard"),
            ("private plum", "Hidden", .restricted, "Orchard"), ("secret fig", "Secret", .secret, "Orchard"),
            ("private cherry", "Secluded Room", .restricted, "Secluded Wing"),
        ]
        var drawers: [Drawer] = []
        for (content, room, sensitivity, wing) in rows {
            drawers.append(try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: room, latticeAnchor: .udc("510"),
                addedBy: "test", embeddingModelID: "test-model", sensitivity: sensitivity,
                confidence: .high, wing: wing), now: now))
        }
        _ = try await estate.rebinRoom(wing: "Orchard", room: "Alpha", now: now)
        _ = try await estate.rebinRoom(wing: "Orchard", room: "Hidden", now: now)
        return SnapshotEstate(estate: estate, kit: kit, handle: handle, drawers: drawers, storage: storage, now: now)
    }

    func snapshot(_ log: SnapshotLog, previous: String? = nil) async throws {
        _ = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: now, previousFingerprint: previous
        ) { _, _, data, fingerprint in await log.append(data, fingerprint) }
    }
}

func body(_ data: Data) throws -> [String: Any] {
    try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
}

func makeGovernorEstate(
    ownerIdentifier: String = "governor-graph-analytics-test",
    now: Date = Date(timeIntervalSince1970: 5_000_000)
) async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
    let handle = try await kit.open(storage: storage, owner: owner, now: now)
    return (kit, handle)
}

func waitUntil(_ condition: () async -> Bool) async -> Bool {
    for _ in 0..<500 {
        if await condition() { return true }
        try? await Task.sleep(nanoseconds: 10_000_000)
    }
    return await condition()
}

actor GraphAnalyticsCallLog {
    private(set) var receivedNow: [Date] = []

    func record(_ now: Date) {
        receivedNow.append(now)
    }

    func callCount() -> Int {
        receivedNow.count
    }
}
