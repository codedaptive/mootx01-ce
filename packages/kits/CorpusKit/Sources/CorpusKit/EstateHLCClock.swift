import Foundation
import PersistenceKit
import SubstrateTypes
import Synchronization

/// Shared lifetime is the Storage instance's lifetime, not an opener or queue mount.
/// The two sequence locks are leaf locks: neither acquires another lock while
/// held, and they are never held together. A caller may hold its own state lock
/// while taking either clock lock; storage reads happen outside the clock locks.
final class EstateHLCClock: Sendable {
    private struct Entry {
        weak var storage: (any Storage & AnyObject)?
        let clock: EstateHLCClock
    }
    private static let registry = Mutex<[ObjectIdentifier: Entry]>([:])

    private enum ChunkState {
        /// No seed yet. The associated value is the floor `raise(atLeast:)`
        /// remembered before the seed arrived (node 1), nil when none was.
        case unseeded(floor: HLC?)
        case pending(HLC?)
        case ready(HLCGenerator)
    }
    private let chunk = Mutex<ChunkState>(.unseeded(floor: nil))
    /// The queue clock; the registry starts every estate at node 1 with no history.
    let queue = Mutex<HLCGenerator>(HLCGenerator(nodeID: 1))

    /// The greater (physical, logical) of two optional stamps as `selectChunkSeed`
    /// picks it, as an HLC on node 1; nil when both are nil.
    private static func greaterSeed(_ lhs: HLC?, _ rhs: HLC?) -> HLC? {
        selectChunkSeed([lhs, rhs].compactMap { $0.map { (physical: $0.physicalTime, logical: $0.logicalCount) } })
            .map { HLC(physicalTime: $0.physical, logicalCount: $0.logical, nodeID: 1) }
    }

    static func shared(storage: any Storage) throws -> EstateHLCClock {
        let instance = try corpusStorageInstance(storage)
        return registry.withLock { entries in
            entries = entries.filter { $0.value.storage != nil }
            let key = ObjectIdentifier(instance)
            if let entry = entries[key], entry.storage === instance { return entry.clock }
            let clock = EstateHLCClock()
            entries[key] = Entry(storage: instance, clock: clock)
            return clock
        }
    }

    var needsSeed: Bool {
        chunk.withLock { state in
            if case .unseeded = state { return true }
            return false
        }
    }

    /// First completed read wins; a competing opener cannot rewind a live clock.
    /// The installed seed is the greater of `persisted` and any floor a raise
    /// remembered while the clock was unseeded.
    func seed(_ persisted: HLC?) {
        chunk.withLock { state in
            if case .unseeded(let floor) = state { state = .pending(Self.greaterSeed(persisted, floor)) }
        }
    }

    /// Raise the chunk clock to at least `floor`, so no later chunk stamp is at
    /// or before it (the erasure clock floor, S-218 item 4: a later ingest is a
    /// later stamp). The inbound seam calls this when it stores an erasure
    /// stamp, and `Corpus.expunge(sourceID:now:)` calls it with the greatest
    /// stamp of the source's held chunks before it mints the erasure stamp.
    /// Only (physical, logical) count, normalised as `selectChunkSeed`
    /// normalises a persisted row: a negative physical time raises nothing and
    /// a negative logical count reads as 0.
    ///
    /// - unseeded: the floor is remembered (the greater of any earlier one and
    ///   `floor`), and `seed(_:)` installs the greater of the persisted seed
    ///   and it, so a raise that lands before the open seed is not lost.
    /// - pending(seed): the seed becomes the greater of seed and `floor`.
    /// - ready(generator): the generator's last (physical, logical) becomes the
    ///   greater of its own and `floor`'s.
    /// A raise never lowers the clock.
    func raise(atLeast floor: HLC) {
        guard let raised = selectChunkSeed([(physical: floor.physicalTime, logical: floor.logicalCount)])
        else { return }
        let raisedStamp = HLC(physicalTime: raised.physical, logicalCount: raised.logical, nodeID: 1)
        chunk.withLock { state in
            switch state {
            case .unseeded(let remembered):
                state = .unseeded(floor: Self.greaterSeed(remembered, raisedStamp))
            case .pending(let seed):
                state = .pending(Self.greaterSeed(seed, raisedStamp))
            case .ready(let generator):
                let last = generator.currentTime()
                guard (raised.physical, raised.logical) > (last.physicalTime, last.logicalCount) else { return }
                state = .ready(HLCGenerator(nodeID: generator.nodeID,
                                            lastPhysical: raised.physical, lastLogical: raised.logical))
            }
        }
    }

    func chunkStamps(count: Int, now: Int64) throws -> [HLC] {
        let now = max(0, now)
        return try chunk.withLock { state in
            var generator: HLCGenerator
            switch state {
            case .unseeded:
                throw CorpusKitError.invalidConfiguration("Estate chunk clock must be seeded before stamping")
            case .pending(let seed):
                guard count > 0 else { return [] }
                generator = seed.map {
                    HLCGenerator(nodeID: 1, lastPhysical: $0.physicalTime, lastLogical: $0.logicalCount)
                } ?? HLCGenerator(nodeID: 1)
            case .ready(let current): generator = current
            }
            // Stamp on a local copy and commit only when every stamp succeeded,
            // so an exhausted call commits nothing and leaves the clock in its
            // prior state. Exhaustion itself is permanent: a committed generator
            // at Int64.max physical time throws on every later carry.
            var stamps: [HLC] = []
            stamps.reserveCapacity(count)
            for _ in 0..<count { stamps.append(try sendPackedHLC(&generator, now: now)) }
            state = .ready(generator)
            return stamps
        }
    }

    func stampChunks(_ chunks: [Chunk], now: Date) throws -> [Chunk] {
        let stamps = try chunkStamps(count: chunks.count, now: max(0, EpochMillis.from(now)))
        return Chunker.stamp(chunks, with: stamps)
    }

    func queueStamp(now: Date) throws -> HLC {
        // QueueKit stores the full stamp. Plain send preserves its physical
        // work instant and full logical count without packed-domain carry; it
        // refuses only at the generator's top, leaving the queue clock unchanged.
        try queue.withLock { try sendHLC(&$0, now: EpochMillis.from(now)) }
    }
}
