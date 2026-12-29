import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureSyncTests {
    // MARK: - Fixed values

    /// UUIDv5 of source-S at (100,0,1), shared fixture e1.
    static let v1ErasureKey = "691659EF-2F6E-59C5-8109-AEECB39D7D2F"

    // Whole-second instants, so the Unix-epoch milliseconds are exact and the
    // ISO8601 `removed_at` text round-trips without a fractional part.
    static let tForeign = Date(timeIntervalSince1970: 1_800_000_050)
    /// A sender's clock running ahead of the receiver's expunge instant (G14).
    static let tAhead = Date(timeIntervalSince1970: 1_800_000_500)

    /// The node id the C-origin rows carry (the local chunk clock stamps node 1).
    static let deviceCNode: Int32 = 7

    /// Unix-epoch milliseconds of a whole-second instant.
    static func millis(_ date: Date) -> Int64 {
        Int64(date.timeIntervalSince1970) * 1000
    }

    /// A fixed UUID per C-origin chunk, so a failure names a stable id.
    func foreignID(_ n: Int) -> UUID {
        UUID(uuidString: String(format: "C0000000-0000-4000-8000-%012lX", n))!
    }

    /// Test-only normal initialization of the public CloudKit side declaration.
    /// This supplies schema coverage, not a real CloudKit engine or transport proof.
    struct O2CloudKitSchemaEngine: SyncEngine {
        func enable(manifest: SyncManifest, storage: any Storage) async throws {
            try await CKSideSchema.ensure(storage: storage)
        }
        func disable() async throws {}
        func push() async throws -> SyncReceipt {
            SyncReceipt(pushed: 0, pulled: 0, conflicts: 0, timestamp: tExpunge)
        }
        func pull() async throws -> SyncReceipt {
            SyncReceipt(pushed: 0, pulled: 0, conflicts: 0, timestamp: tExpunge)
        }
        func subscribe() -> AsyncStream<SyncEvent> { AsyncStream { $0.finish() } }
        var state: SyncState { get async { .disabled } }
    }

    // MARK: - Devices

    /// The storage backend a seam gate runs on.
    enum CorpusErasureBackend: String, Sendable, CaseIterable, CustomTestStringConvertible {
        case inMemory
        case sqlite
        var testDescription: String { rawValue }
    }

    /// A standalone corpus estate on `backend`, opened once by a `Corpus` so it
    /// declares `chunks` and `corpus_erasures`.
    func makeEstate(on backend: CorpusErasureBackend, _ name: String) async throws -> any Storage {
        switch backend {
        case .inMemory:
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            _ = try await Corpus(storage: storage)
            return storage
        case .sqlite:
            return try await makeDevice(name, prefix: "corpus-erasure-").storage
        }
    }

    // MARK: - Test arguments

    /// Which chunk clock state B is in when a peer's erasure arrives.
    enum ReceiverClock: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// Seeded at open from an empty estate, nothing stamped yet.
        case seededEmpty
        /// Has stamped chunks of its own (another source) before E arrives.
        case stamping
        var testDescription: String { rawValue }
    }

    /// How the erasure covering B's chunks arrives.
    enum CoveringErasure: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// A peer's erasure row through B's seam.
        case inbound
        /// `Corpus.expunge(sourceID:now:)` on B.
        case localExpunge
        var testDescription: String { rawValue }
    }

    /// A conflict target a caller can name on `upsertSync` other than `["id"]`.
    enum CallerConflictTarget: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// `["source_id"]`: on InMemory it matches any held row of the source.
        case sourceID
        /// `[]`: on InMemory it matches the first held row of the table.
        case empty
        var columns: [String] {
            switch self {
            case .sourceID: return ["source_id"]
            case .empty: return []
            }
        }
        var testDescription: String { rawValue }
    }

    /// A held chunk whose stamp columns cannot be read as an in-range stamp.
    enum UnreadableChunkStamp: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// logical_count = 2^31, one past Int32.
        case logicalPastInt32
        /// node_id = 2^31, one past Int32.
        case nodePastInt32
        /// physical_time holds text (SQLite keeps non-numeric text in an INT column).
        case physicalNotInteger
        var testDescription: String { rawValue }
    }

    /// Which scrub runs over the held rows.
    enum BoundedScrubPath: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// `BundleStore.scrubText(sourceID:coveredBy:)`, the public bounded scrub.
        case bundleStore
        /// An inbound erasure row through the seam.
        case inboundErasure
        /// `Corpus.expunge(sourceID:now:)` on the device holding the rows.
        case expunge
        var testDescription: String { rawValue }
    }
}
