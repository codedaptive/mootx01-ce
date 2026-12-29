import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes

protocol ImportTailFactPassEstate {}

struct StubImportFactEncoder: SpanEncoder {
    let spec = EncoderModelSpec(
        modelID: "stub-import-fact-encoder", modelVersion: "v1", dim: 4,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "stub",
        windowWords: 4, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0, 0, 0] } }
}

extension ImportTailFactPassEstate {
    static var now: Date { Date(timeIntervalSince1970: 1_790_000_000) }

    func retrainDirectory(_ name: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-\(name)-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    func acquireImportLease(in dir: URL, stream: String = "duty-claim-retrain-basis", token: String) throws -> DrainLease {
        let lease = DrainLease(directory: dir, stream: stream, instanceToken: token)
        try #require(lease.tryAcquire(now: Date(timeIntervalSince1970: 4_102_444_800)))
        return lease
    }

    func provisionReimportEstate(
        at dir: URL, estateName: String, owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle, EstateConfiguration) {
        let url = dir.appendingPathComponent("estate.sqlite")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: try SQLiteStorage(configuration: configuration),
            owner: OwnerCredentials(ownerIdentifier: owner),
            params: EstateProvisionParams(
                estateName: estateName, kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none,
                lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle, configuration)
    }

    func retrainJobCount(configuration: EstateConfiguration) async throws -> Int {
        let storage = try SQLiteStorage(configuration: try configuration.queueSibling(filename: "queue.sqlite"))
        try await PersistenceKitBackend.openSchema(on: storage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: storage))
        return try await queue.liveJobs(stream: StreamID(rawValue: "duty-retrain-basis")).count
    }

    func writeRetrainSeed(in dir: URL) throws -> URL {
        let seed = dir.appendingPathComponent("seed.json")
        try #"{"format_version":1,"name":"retrain","records":[{"id":"alpha","content":"alpha project notes","event_time":"2026-01-01T09:00:00Z","room":"research"}]}"#
            .write(to: seed, atomically: true, encoding: .utf8)
        return seed
    }

    func writeRetrainVault(in dir: URL) throws -> URL {
        let vault = dir.appendingPathComponent("vault", isDirectory: true)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        try "---\nroom: research\n---\nThe alpha project notes.\n"
            .write(to: vault.appendingPathComponent("Alpha.md"), atomically: true, encoding: .utf8)
        return vault
    }

    func waitForDerivedRebuild(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let deadline = ContinuousClock.now + .seconds(60)
        while await kit.derivedRebuildActive(for: handle), ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(100))
        }
    }

    func provisionPalaceEncodeEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        let token: NewEstateDatabase? = if case let .new(new) = state { new } else { nil }
        let handle = try await kit.provision(
            newDatabase: try #require(token), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "palace-encode-tests"),
            params: EstateProvisionParams(estateName: "Palace Encode Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    func estateWithAnOwedFact(
        wrappingStorage: @Sendable (any Storage) -> any Storage = { $0 }
    ) async throws -> (GeniusLocusKit, EstateHandle) {
        let (kit, handle, _) = try await estateWithAnOwedFactAndStorage(wrappingStorage: wrappingStorage)
        return (kit, handle)
    }

    func estateWithAnOwedFactAndStorage(
        wrappingStorage: @Sendable (any Storage) -> any Storage = { $0 }
    ) async throws -> (GeniusLocusKit, EstateHandle, any Storage) {
        let kit = GeniusLocusKit()
        let rawStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = wrappingStorage(rawStorage)
        let owner = OwnerCredentials(ownerIdentifier: "import-fact-pass")
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.now)
        let corpus = try await CorpusContentEngine(
            storage: rawStorage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate), models: [.deterministic])
        await kit.registerVectorStore(corpus.sharedVectorStore, for: handle)
        _ = try await kit.captureKGFact(handle, id: "fact-owed", subject: "alpha project",
                                        predicate: "is owned by", object: "the beta team",
                                        now: Self.now)
        await kit.registerSpanEncoder(StubImportFactEncoder(), for: handle)
        #expect(try await factLanePending(kit, handle) == 1)
        return (kit, handle, storage)
    }

    func factLanePending(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Int {
        try #require(try await kit.drainStatuses(handle, now: Self.now).first { $0.name == DrainStatus.factVectorsName }).pending
    }
}

actor ImportTailFactGate {
    private(set) var reached = false
    private var released = false

    func hold() async throws {
        reached = true
        let deadline = Date().addingTimeInterval(10)
        while !released && Date() < deadline {
            try await Task.sleep(for: .milliseconds(100))
        }
    }

    func release() { released = true }
    func signal() { reached = true }
}
