// Past 150 lines: the six S-248 cases (a terminal erasure fact is kept and scrubs, and allocation refuses); one spec item's tests.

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
    // MARK: S-248: a valid terminal erasure fact is kept and scrubs; allocation refuses

    /// GUARD. A local expunge at the packed top keeps its fact and scrubs the
    /// source: the minted stamp is (Int64.max, 65535), the erasure row stays, and
    /// every chunk of S is scrubbed. S-248 keeps the terminal fact (no admission
    /// policy); the existing local path already does.
    /// No Rust twin: no Rust test covers local terminal expunge and scrub.
    @Test func s248LocalTerminalExpungeKeepsTheFactAndScrubs() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s248-keep", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await seedTopChunk(device, source: sourceS, logical: 65534)
            let top = try await reopen(device)
            try await top.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let heldFold = try await CorpusErasureStore(storage: top.storage).erasureStamp(sourceID: sourceS)
            let held = try #require(heldFold)
            #expect(held.physicalTime == Int64.max && held.logicalCount == 65535,
                    "the terminal expunge minted \(held), not (Int64.max, 65535)")
            let rows = try await chunkRows(top.storage, source: sourceS)
            #expect(!rows.isEmpty && rows.allSatisfy(isScrubbed), "the terminal expunge did not scrub S")
        }
    }

    /// GUARD. After the terminal expunge above, an ingest of an unrelated source
    /// refuses with counterExhausted, and the refusal survives a reopen (S-248).
    /// No Rust twin: no Rust test covers allocation after local terminal expunge and reopen.
    @Test func s248LocalTerminalFactRefusesUnrelatedAllocationAndReopenKeepsIt() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s248-refuse", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await seedTopChunk(device, source: sourceS, logical: 65534)
            let top = try await reopen(device)
            try await top.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let refused = await thrownError {
                try await top.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(refused as? CorpusKitError == .counterExhausted,
                    "an unrelated allocation after the terminal fact did not refuse: \(String(describing: refused))")

            let reopened = try await reopen(top)
            let refusedAgain = await thrownError {
                try await reopened.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(refusedAgain as? CorpusKitError == .counterExhausted,
                    "the refusal did not survive a reopen: \(String(describing: refusedAgain))")
        }
    }

    /// A peer's valid terminal erasure (the fixture's e6: physical Int64.max,
    /// logical 65535, node Int32.max) is kept, and the held chunks it covers are
    /// scrubbed on arrival. Red today because the current key rule refuses the
    /// S-250 key the fixture carries (see s250InboundAcceptsTheFixtureKeyedErasureRows),
    /// so this does not by itself show an S-248 defect; the keep and scrub
    /// assertions run once that key is accepted.
    @Test func s248InboundTerminalFactIsKeptAndScrubs() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let terminal = try erasureVector("e6_packed_maximum_stamp")
            let receiver = try await makeDevice("s248-inbound", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let error = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: terminal.expectedUuid, source: sourceS,
                                                stamp: fixtureStamp(terminal)),
                                  to: receiver.storage)
            }
            #expect(error == nil, "the terminal erasure was refused: \(String(describing: error))")
            let held = try await CorpusErasureStore(storage: receiver.storage).erasureStamp(sourceID: sourceS)
            #expect(held == fixtureStamp(terminal), "the terminal erasure fact was not kept")
            let rows = try await chunkRows(receiver.storage, source: sourceS)
            #expect(!rows.isEmpty && rows.allSatisfy(isScrubbed), "the terminal erasure did not scrub S")
        }
    }

    /// The inbound terminal fact (the fixture's e6, keyed e57b94b2, the S-250
    /// key of source-S at the packed maximum) is kept on a receiver that holds
    /// text of S. An unrelated-source allocation then refuses with counterExhausted,
    /// and the refusal and the kept fact both survive a reopen (S-248). Red first
    /// on the S-250 key refusal (see s250InboundAcceptsTheFixtureKeyedErasureRows),
    /// so the refusal assertions run once that key is accepted.
    @Test func s248InboundTerminalFactRefusesUnrelatedAllocationAndReopenKeepsIt() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let terminal = try erasureVector("e6_packed_maximum_stamp")
            let receiver = try await makeDevice("s248-inbound-refuse", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let error = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: terminal.expectedUuid, source: sourceS,
                                                stamp: fixtureStamp(terminal)),
                                  to: receiver.storage)
            }
            #expect(error == nil, "the terminal erasure was refused: \(String(describing: error))")

            let refused = await thrownError {
                try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(refused as? CorpusKitError == .counterExhausted,
                    "an unrelated allocation after the inbound terminal fact did not refuse: \(String(describing: refused))")

            let reopened = try await reopen(receiver)
            let refusedAgain = await thrownError {
                try await reopened.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(refusedAgain as? CorpusKitError == .counterExhausted,
                    "the refusal did not survive a reopen: \(String(describing: refusedAgain))")
            let held = try await CorpusErasureStore(storage: reopened.storage).erasureStamp(sourceID: sourceS)
            #expect(held == fixtureStamp(terminal), "the inbound terminal fact was not kept across the reopen")
        }
    }

    /// An inbound erasure at the packed boundary below the maximum (the
    /// fixture's e7: source-S at (Int64.max, 65534, Int32.max), keyed 6dc95a60) leaves
    /// one usable stamp: an unrelated allocation takes 65535, and the next one refuses
    /// with counterExhausted (S-248). Red first on the S-250 key refusal, as the
    /// terminal inbound test is.
    @Test func s248InboundBoundaryBelowMaximumStaysUsable() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let boundary = try erasureVector("e7_packed_boundary_stamp")
            let receiver = try await makeDevice("s248-inbound-boundary", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let error = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: boundary.expectedUuid, source: sourceS,
                                                stamp: fixtureStamp(boundary)),
                                  to: receiver.storage)
            }
            #expect(error == nil, "the boundary erasure was refused: \(String(describing: error))")

            let usable = await thrownError {
                try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(usable == nil, "the stamp below the packed maximum was refused: \(String(describing: usable))")
            let refused = await thrownError {
                try await receiver.corpus.ingest(textT, sourceID: "source-U", now: tReingest)
            }
            #expect(refused as? CorpusKitError == .counterExhausted,
                    "the stamp past the packed maximum was not refused: \(String(describing: refused))")
        }
    }

    /// GUARD. A seed at the packed logical boundary below the maximum is usable:
    /// logical 65534 at the true physical top gives one more stamp (65535), and
    /// the next one refuses. Seeded by a raw chunk row, as ChunkClockRefusalTests does.
    /// No Rust twin: no Rust test seeds this boundary from a chunk.
    @Test func s248PackedBoundaryBelowMaximumStaysUsable() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let first = try await makeDevice("s248-boundary", prefix: "corpus-erasure-phase-b-")
            try await seedTopChunk(first, source: "source-seed", logical: 65534)
            let device = try await reopen(first)
            let usable = await thrownError {
                try await device.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
            }
            #expect(usable == nil, "the stamp below the packed maximum was refused: \(String(describing: usable))")
            let refused = await thrownError {
                try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)
            }
            #expect(refused as? CorpusKitError == .counterExhausted,
                    "the stamp past the packed maximum was not refused")
        }
    }
}
