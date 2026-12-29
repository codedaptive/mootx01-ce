import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    // MARK: Clock floor and frontier arrival (S-218, S-248, S-249)

    /// A live held frontier raises every allocation route. The public record raises
    /// no clock, so each route must raise its own allocation above F and name the
    /// frontier in its id (fixture c10). The sharded case records an unrelated fact
    /// after seeding, without receipt's clock raise: the input's allocated stamp stays below it.
    /// This checks no new raise from the unrelated fact, not an override of an existing clock floor.
    @Test func heldFrontierRaisesLiveAllocations() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let direct = try await makeDevice("held-direct", prefix: "corpus-erasure-phase-b-")
            try await allocateAboveHeldFrontier(storage: direct.storage, corpus: direct.corpus) {
                try await direct.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            }

            let batch = try await makeDevice("held-batch", prefix: "corpus-erasure-phase-b-")
            try await allocateAboveHeldFrontier(storage: batch.storage, corpus: batch.corpus) {
                try await batch.corpus.ingestBatch([(text: textS, sourceID: sourceS, now: tIngest)])
            }

            let serialStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let serial = try await Corpus(storage: serialStorage)
            try await allocateAboveHeldFrontier(storage: serialStorage, corpus: serial) {
                try await serial.ingestBatchImport([(text: textS, sourceID: sourceS, now: tIngest)])
            }

            let sharded = try await makeDevice("held-sharded", prefix: "corpus-erasure-phase-b-")
            let shardedStamp = try await allocateAboveHeldFrontier(
                storage: sharded.storage, corpus: sharded.corpus) {
                _ = try await CorpusErasureStore(storage: sharded.storage)
                    .recordErasure(sourceID: Self.sourceU, stamp: Self.unrelatedFrontier)
                try await sharded.corpus.ingestBatchImport([(text: textS, sourceID: sourceS, now: tIngest)])
            }
            #expect(shardedStamp < Self.unrelatedFrontier,
                    "the sharded import raised its clock to a frontier of a source absent from its input")

            // The mounted encode worker may claim the job first, so the route waits on
            // the existing encode barrier instead of counting a manual drain.
            let encode = try await makeDevice("held-encode", prefix: "corpus-erasure-phase-b-")
            try await withMountedQueue(encode.corpus) {
                _ = try await allocateAboveHeldFrontier(storage: encode.storage, corpus: encode.corpus) {
                    try await encode.corpus.enqueueIngest(textS, sourceID: sourceS, now: tIngest)
                    try await encode.corpus.awaitIngestDrain(timeout: .seconds(20))
                }
            }

            let queued = try await makeDevice("held-import-queue", prefix: "corpus-erasure-phase-b-")
            try await withMountedQueue(queued.corpus) {
                _ = try await allocateAboveHeldFrontier(storage: queued.storage, corpus: queued.corpus) {
                    try await queued.corpus.enqueueIngestBatchImport([(text: textS, sourceID: sourceS, now: tIngest)])
                    let importQueue = try #require(await queued.corpus.importQueue)
                    try await importQueue.awaitDrain(stream: Corpus.importStreamID, timeout: .seconds(20))
                }
            }
        }
    }

    /// Expunge takes the greater of the held fact and the chunk floor, so a fact
    /// recorded above the clock is never reused. With no chunks of S, an expunge
    /// mints strictly above a live held fact and keeps that fact's row. At the packed
    /// top (fixture e6) the mint refuses with counterExhausted, the fact rows do not
    /// change, and the refusal holds after a reopen.
    @Test func expungeAdvancesBeyondLiveHeldFactWithoutChunks() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let live = try await makeDevice("expunge-live", prefix: "corpus-erasure-phase-b-")
            try await expectExpungeMintsAboveHeldFact(live)

            let top = try await makeDevice("expunge-top", prefix: "corpus-erasure-phase-b-")
            try await expectTerminalExpungeRefusesAndHoldsRows(top)
        }
    }

    /// A frontier that arrives after a chunk is stamped and before its canonical
    /// transaction scrubs that chunk and keeps its allocated id and stamp. That chunk
    /// contributes no derived work. Two routes run: direct ingest and serial import.
    /// The base is SQLite, but the decorator is not a concrete `SQLiteStorage`, so this
    /// interleaving test does not run the sharded route.
    @Test func transactionFrontierScrubsAllocatedChunkBeforeDerivedWork() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let target = try chunkVector("c1_no_frontier_three_field")

            let direct = try await makeArrivalRig("arrival-direct")
            try await expectArrivalScrubs(direct, target: target) {
                try await direct.corpus.ingest(target.text, sourceID: sourceS, now: tIngest)
            }

            let serial = try await makeArrivalRig("arrival-serial")
            try await expectArrivalScrubs(serial, target: target) {
                try await serial.corpus.ingestBatchImport([(text: target.text, sourceID: sourceS, now: tIngest)])
            }
        }
    }
}
