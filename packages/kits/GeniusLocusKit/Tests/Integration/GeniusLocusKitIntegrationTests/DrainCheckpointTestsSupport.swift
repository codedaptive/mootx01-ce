import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

// DrainCheckpointTests support: the fixed instant, the WAL index reader, the encode-stream drain the
// room-rollup and fresh-centroid cases share, the Merkle root walk, and the two recorders those cases use.

extension DrainCheckpointTests {

    static let now = Date(timeIntervalSince1970: 1_800_000_000)

    /// The WAL index header of `db`'s `-shm` file: (mxFrame, nBackfill,
    /// nBackfillAttempted). Offsets are SQLite's wal-index layout: the first
    /// header copy holds mxFrame at byte 16; the checkpoint info that follows
    /// the two 48-byte header copies holds nBackfill at 96 and
    /// nBackfillAttempted at 128. Native byte order.
    func walIndex(_ db: URL) throws -> (frames: UInt32, backfilled: UInt32, attempted: UInt32) {
        let shm = try Data(contentsOf: URL(fileURLWithPath: db.path + "-shm"))
        func word(_ at: Int) -> UInt32 { shm.subdata(in: at..<at + 4).withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) } }
        return (word(16), word(96), word(128))
    }

    /// Put every drawer owed an encode on the encode stream, as an import's
    /// tail does, and wait for the drain worker to settle it. Its `onEncoded`
    /// rider rolls the rooms up.
    func encodeAll(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let corpus = try #require(await kit.corpusKits[handle])
        let estate = try await kit.estate(for: handle)
        let sweep = try await kit.missingDrawerChanges(corpus: corpus, estate: estate, among: nil, now: Self.now)
        for start in stride(from: 0, to: sweep.changes.count, by: 1024) {
            try await corpus.enqueueChangeBatch(Array(sweep.changes[start..<min(start + 1024, sweep.changes.count)]))
        }
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(600))
    }

    /// Every node's stored Merkle root, walked from the estate root.
    func merkleRoots(_ estate: Estate) async throws -> [UUID: String] {
        var out: [UUID: String] = [:]
        var pending = [try #require(try await estate.nodeStore.rootNode())]
        while let node = pending.popLast() {
            out[node.id] = node.merkleRoot.map { "\($0)" } ?? "nil"
            pending += try await estate.nodeStore.childNodes(parentId: node.id)
        }
        return out
    }
}

/// Counts reports from a host observer.
final class RebuildCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var value = 0
    var count: Int { lock.withLock { value } }
    func add() { lock.withLock { value += 1 } }
}

/// The drawer count of each encode drain pass, in arrival order.
actor PassSizes {
    private(set) var sizes: [Int] = []
    func add(_ count: Int) { sizes.append(count) }
}
