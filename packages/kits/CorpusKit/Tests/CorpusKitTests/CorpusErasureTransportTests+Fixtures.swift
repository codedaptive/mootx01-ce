// Past 150 lines: the fixed values, devices and peers for CorpusErasureTransportTests's tests; one file keeps the helpers its tests share.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureTransportTests {
    // MARK: - Fixed values

    // A whole-second instant: the HLC physical time is its Unix-epoch milliseconds.
    static let tBetween = Date(timeIntervalSince1970: 1_800_000_150)

    /// The fixture's c10 (`corpus_erasure_identity_vectors.json`): source-S, the transport text,
    /// at offset 0, named under the frontier that E1 mints at (1800000100000, 0, 1).
    static let lateChunkID = UUID(uuidString: "c67fad5e-2d76-5672-a30e-3af2335e7d65")!

    // MARK: - Devices and peers

    /// One device: a standalone Corpus over its own on-disk SQLite estate.
    struct TransportDevice: Sendable {
        let storage: SQLiteStorage
        let corpus: Corpus
    }

    /// One device's Federation engine, enabled on the device's estate.
    struct Peer {
        let engine: FederationSyncEngine
        let device: TransportDevice
    }

    func makeDevice(_ name: String) async throws -> TransportDevice {
        let url = TestScratch.directory
            .appendingPathComponent("corpus-erasure-transport-\(name)-\(UUID().uuidString).sqlite3")
        let storage = try await runBlockingTestWork {
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        }
        return TransportDevice(storage: storage, corpus: try await Corpus(storage: storage))
    }

    /// A device whose engine is enabled before any local fact is written. The engine is
    /// handed the CorpusKit inbound storage, so its pulls apply CorpusKit's inbound rules.
    func peer(_ name: String, on relay: any Relay) async throws -> Peer {
        let device = try await makeDevice(name)
        let engine = FederationSyncEngine(relay: relay)
        try await CorpusKitSync.enable(engine: engine, kind: .federation,
                                       manifest: CorpusKitSync.manifest(zoneIdentifier: "transport"),
                                       storage: device.storage)
        return Peer(engine: engine, device: device)
    }

    /// Pairs two peers. One call drives both legs of the handshake (FederationRefusalLogTests).
    func pair(_ a: Peer, _ b: Peer) async throws {
        try await a.engine.pair(with: b.engine, family: HyperplaneFamilySpec(seed: 7))
    }

    /// One push from `sender`, then one pull on `receiver`.
    func sync(_ sender: Peer, _ receiver: Peer) async throws {
        _ = try await sender.engine.push()
        _ = try await CorpusKitSync.pull(engine: receiver.engine, corpus: receiver.device.corpus)
    }

    func retire(_ peers: Peer...) async throws {
        for peer in peers {
            try await peer.engine.disable()
        }
    }

    /// A Relay that redelivers. It forwards every send and drain to a FederationRelay through the
    /// public Relay methods. Once armed (after pairing, so the handshake is not doubled), each
    /// drain also returns the envelopes the recipient's previous drain returned: the same signed
    /// envelope, delivered a second time.
    final class DuplicatingRelay: Relay, @unchecked Sendable {
        // @unchecked: `inner` is a Sendable relay; the batches, the armed flag and the count are guarded by `lock`.
        private let inner: FederationRelay
        private let lock = NSLock()
        private var armed = false
        private var lastBatch: [Data: [SignedEnvelope]] = [:]
        private var redelivered = 0

        init(inner: FederationRelay) {
            self.inner = inner
        }

        /// Starts redelivery. Called after the pairs are made.
        func arm() {
            lock.lock()
            defer { lock.unlock() }
            armed = true
        }

        /// Envelopes this relay has redelivered so far.
        var redeliveries: Int {
            lock.lock()
            defer { lock.unlock() }
            return redelivered
        }

        func send(to recipient: Data, message: SignedEnvelope) throws {
            try inner.send(to: recipient, message: message)
        }

        func drain(for recipient: Data) -> [SignedEnvelope] {
            let fresh = inner.drain(for: recipient)
            lock.lock()
            defer { lock.unlock() }
            guard armed else { return fresh }
            let again = lastBatch[recipient] ?? []
            redelivered += again.count
            lastBatch[recipient] = fresh
            return fresh + again
        }
    }

    // MARK: - Outbox and row reads

    /// The queued `_fed_outbox` rows for `table` on the device.
    func queued(_ device: TransportDevice, table: String) async throws -> Int {
        let outbox = FederationSyncEngine.outboxTable
        return try await device.storage.rowStore.count(
            table: outbox,
            where: .eq(Column(table: outbox, name: "table_name"), .text(table)))
    }

    /// Waits on committed outbox changes until `table` has more queued rows than
    /// `before`. Subscribe before the initial count so an append cannot fall between
    /// checking the rows and waiting for its notification. The failure bound is five seconds.
    func waitForMore(_ device: TransportDevice, table: String, before: Int) async throws -> Bool {
        let changes = device.storage.observer.observe(
            table: FederationSyncEngine.outboxTable, events: [.insert, .update])
        return try await withThrowingTaskGroup(of: Bool.self) { group in
            group.addTask {
                for await _ in changes {
                    if try await queued(device, table: table) > before { return true }
                }
                return false
            }
            group.addTask {
                if try await queued(device, table: table) > before { return true }
                try await Task.sleep(for: .seconds(5))
                return false
            }
            defer { group.cancelAll() }
            return try await group.next() ?? false
        }
    }

    /// Every chunk row of `source`, scrubbed or not.
    func chunkRows(_ device: TransportDevice, source: String) async throws -> [StorageRow] {
        try await device.storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    /// The chunk rows of `source` that still hold text.
    func liveRows(_ device: TransportDevice, source: String) async throws -> [StorageRow] {
        try await chunkRows(device, source: source).filter { !text(of: $0).isEmpty }
    }

    /// The ids of every chunk row of `source`.
    func chunkIDs(_ device: TransportDevice, source: String) async throws -> Set<UUID> {
        let rows = try await chunkRows(device, source: source)
        return Set(rows.compactMap(rowID))
    }

    /// The erasure rows held for `source`.
    func erasureRows(_ device: TransportDevice, source: String) async throws -> [StorageRow] {
        try await device.storage.rowStore.query(
            table: CorpusErasureStore.tableName,
            where: .eq(Column(table: CorpusErasureStore.tableName, name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    /// The folded erasure frontier for `source` on the device.
    func frontier(_ device: TransportDevice, source: String) async throws -> HLC? {
        try await CorpusErasureStore(storage: device.storage).erasureStamp(sourceID: source)
    }

    /// The `text` column of a chunk row; empty when the row is scrubbed.
    func text(of row: StorageRow) -> String {
        if case let .text(value)? = row["text"] { return value }
        return ""
    }

    /// The `id` column of a chunk row, read as a UUID or as canonical UUID text.
    func rowID(_ row: StorageRow) -> UUID? {
        switch row["id"] {
        case .uuid(let id)?: return id
        case .text(let value)?: return UUID(uuidString: value)
        default: return nil
        }
    }

    /// The sources of the recall hits for `query` on the device.
    func recallSources(_ device: TransportDevice, _ query: String) async throws -> [String] {
        try await device.corpus.recall(query, limit: 20, now: tReingestLater).map { $0.chunk.sourceID }
    }

    /// The sources of the keyword hits for `query` on the device.
    func keywordSources(_ device: TransportDevice, _ query: String) async throws -> [String] {
        try await device.corpus.bm25TopKBySource(query: query, limit: 20).map { $0.sourceID }
    }
}
