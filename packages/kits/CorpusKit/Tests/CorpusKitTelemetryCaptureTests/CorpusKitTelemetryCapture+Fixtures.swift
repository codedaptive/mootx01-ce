import Foundation
import Synchronization
import CorpusKitTestSupport
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import IntellectusLib
import SynapseKit

extension CorpusKitTelemetryCapture {
    // MARK: - Helper: capturing sink

    /// A sink that records every received StatSample. Thread-safe via NSLock.
    /// Shared by the telemetry suites and the float-lane suites of this target.
    final class CapturingSink: StatsSink, @unchecked Sendable {
        private let lock = NSLock()
        private var _samples: [StatSample] = []

        func receive(_ sample: StatSample) {
            lock.lock()
            _samples.append(sample)
            lock.unlock()
        }

        var samples: [StatSample] {
            lock.lock(); defer { lock.unlock() }
            return _samples
        }

        var count: Int {
            lock.lock(); defer { lock.unlock() }
            return _samples.count
        }

        /// Count of samples whose name starts with the given prefix.
        func count(prefix: String) -> Int {
            lock.lock(); defer { lock.unlock() }
            return _samples.filter {
                if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
                return false
            }.count
        }

        /// All samples whose name starts with the given prefix.
        func samples(prefix: String) -> [StatSample] {
            lock.lock(); defer { lock.unlock() }
            return _samples.filter {
                if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
                return false
            }
        }

        func count(name: String) -> Int {
            lock.lock(); defer { lock.unlock() }
            return _samples.filter {
                if case let .metric(n, _, _, _) = $0 { return n == name }
                return false
            }.count
        }
    }

    // MARK: - Helper: fresh storage

    /// Creates a fresh SQLite-backed storage for each test (via makeScratchStorage()).
    static func makeFreshStorage() async throws -> SQLiteStorage {
        let storage = try makeScratchStorage()
        return storage
    }

    /// Creates a fresh BundleStore against SQLite-backed storage (via makeFreshStorage()).
    static func makeFreshBundleStore() async throws -> BundleStore {
        let storage = try await makeFreshStorage()
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        return BundleStore(storage: storage)
    }

    /// The instant every telemetry fixture insert is given. `created_at` takes it.
    static let telemetryInsertNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// Returns a deterministic test chunk for use in tests.
    static func makeTestChunk(
        sourceID: String = "source-1",
        text: String = "The quick brown fox jumps over the lazy dog."
    ) -> Chunk {
        Chunk(
            id: UUID(uuidString: "CAFEBABE-DEAD-BEEF-0001-000000000001")!,
            sourceID: sourceID,
            startOffset: 0,
            length: text.count,
            text: text,
            hlc: .zero,
            metadata: [:]
        )
    }
}
