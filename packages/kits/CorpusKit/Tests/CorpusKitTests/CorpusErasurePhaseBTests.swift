// CorpusErasurePhaseBTests.swift
//
// Standalone erasure gates (S-248, S-249, S-250, S-251) over `Corpus`,
// `CorpusErasureStore`, `CorpusKitSync.inboundStorage` and the raw row store.
// Tests labelled GUARD pin supporting invariants alongside the erasure scenarios.
//
// Devices are standalone `Corpus` estates on their own on-disk SQLite file (a
// reopen needs a file). Delivery to a device is what a sync engine does today:
// the row goes through `CorpusKitSync.inboundStorage(wrapping:)` as an
// `upsertSync` on `id`. A sender's rows are read from its storage, as sent.
//
// Ingest emits corpuskit.* metrics, so every test that ingests holds
// GlobalTestLock.shared.
//
// Golden values come from `Tests/SharedVectors/corpus_erasure_identity_vectors.json`,
// derived once outside the code. No test recomputes an expected UUID.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

// MARK: - Suite

@Suite("CorpusErasurePhaseB", .serialized, .scratchDirectory)
struct CorpusErasurePhaseBTests {

    // MARK: S-250: one immutable erasure row per erasure, folded to the maximum

    /// Two local expunges leave two rows: the first erasure's row keeps its
    /// stamp and the second erasure is a row of its own. Today one row is raised
    /// in place.
    @Test func s250EachErasureIsItsOwnImmutableRow() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s250-rows", prefix: "corpus-erasure-phase-b-")
            let store = CorpusErasureStore(storage: device.storage)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let firstFold = try await store.erasureStamp(sourceID: sourceS)
            let first = try #require(firstFold)

            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpungeLater)
            let secondFold = try await store.erasureStamp(sourceID: sourceS)
            let second = try #require(secondFold)

            let stamps = try await erasureRows(device.storage).map { storedStamp($0) }
            #expect(stamps.count == 2, "expected two erasure rows for S, found \(stamps.count)")
            #expect(stamps.contains(first), "the first erasure's row was raised in place")
            #expect(stamps.contains(second), "the second erasure has no row of its own")
            #expect(second > first, "the folded frontier did not advance")
        }
    }

    /// The fixture's erasure keys (e1 to e5: source-S at (100,0,1), then the
    /// later physical, later logical, later node variants, and source-T): the
    /// inbound seam accepts each row keyed by v5(source, its own stamp) and
    /// stores it under that UUID.
    @Test func s250InboundAcceptsTheFixtureKeyedErasureRows() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let names = ["e1_source_s_100_0_1", "e2_source_s_later_physical", "e3_source_s_later_logical",
                         "e4_source_s_later_node", "e5_source_t_same_stamp"]
            let receiver = try await makeDevice("s250-golden", prefix: "corpus-erasure-phase-b-")
            var expected: Set<UUID> = []
            for name in names {
                let vector = try erasureVector(name)
                expected.insert(vector.expectedUuid)
                let error = await thrownError {
                    try await deliver("corpus_erasures",
                                      erasureValues(id: vector.expectedUuid, source: vector.sourceId,
                                                    stamp: fixtureStamp(vector)),
                                      to: receiver.storage)
                }
                #expect(error == nil, "\(name): the inbound seam refused a fixture-keyed row: \(String(describing: error))")
            }
            let stored = try await erasureRows(receiver.storage)
            #expect(uuidSet(stored) == expected, "the stored erasure ids are not the fixture's ids")
        }
    }

    /// GUARD. A row whose key is not v5(its own source, its own stamp) is refused
    /// and nothing is stored: a key for another source, and a key whose stamp
    /// differs from the stamp the row carries.
    /// No Rust twin by name: covered by `g13_malformed_or_miskeyed_erasure_is_refused`.
    @Test func s250InboundRefusesAKeyThatIsNotItsOwnSourceAndStamp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let e1 = try erasureVector("e1_source_s_100_0_1")
            let receiver = try await makeDevice("s250-refuse", prefix: "corpus-erasure-phase-b-")
            let wrongLogical = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: e1.expectedUuid, source: sourceS,
                                                stamp: HLC(physicalTime: e1.physicalTime, logicalCount: 2,
                                                           nodeID: e1.nodeId)),
                                  to: receiver.storage)
            }
            #expect(isConstraintViolation(wrongLogical),
                    "a key that does not match its stamp must throw StorageError.constraintViolation; got \(String(describing: wrongLogical))")
            let wrongSource = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: e1.expectedUuid, source: sourceT, stamp: fixtureStamp(e1)),
                                  to: receiver.storage)
            }
            #expect(isConstraintViolation(wrongSource),
                    "a key derived for another source must throw StorageError.constraintViolation; got \(String(describing: wrongSource))")
            let stored = try await erasureRows(receiver.storage)
            #expect(stored.isEmpty, "a refused erasure row was stored")
        }
    }

    /// The per-source legacy key is not the S-250 key: an inbound row under
    /// it, with a valid stamp, must be refused.
    @Test func s250InboundRefusesTheLegacyPerSourceKey() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let e1 = try erasureVector("e1_source_s_100_0_1")
            let receiver = try await makeDevice("s250-legacy", prefix: "corpus-erasure-phase-b-")
            let error = await thrownError {
                try await deliver("corpus_erasures",
                                  erasureValues(id: Self.legacyErasureKey, source: sourceS, stamp: fixtureStamp(e1)),
                                  to: receiver.storage)
            }
            #expect(isConstraintViolation(error),
                    "a row under the legacy per-source key must throw StorageError.constraintViolation; got \(String(describing: error))")
        }
    }

    /// Reversed and duplicate delivery: the later stamp arrives first, then
    /// the earlier one, then both again. Every delivery returns normally, both
    /// rows are held, and the folded frontier is the maximum.
    /// No Rust twin by name: covered by `transport_erasure_delivery_reversed_folds_to_the_maximum` and `transport_erasure_delivery_duplicate_is_a_no_op`.
    @Test func s250ReversedAndDuplicateDeliveryFoldsToTheMaximum() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let early = try erasureVector("e1_source_s_100_0_1")
            let late = try erasureVector("e2_source_s_later_physical")
            let receiver = try await makeDevice("s250-reversed", prefix: "corpus-erasure-phase-b-")
            for vector in [late, early, early, late] {
                let error = await thrownError {
                    try await deliver("corpus_erasures",
                                      erasureValues(id: vector.expectedUuid, source: vector.sourceId,
                                                    stamp: fixtureStamp(vector)),
                                      to: receiver.storage)
                }
                #expect(error == nil, "\(vector.name) was refused: \(String(describing: error))")
            }
            let stored = try await erasureRows(receiver.storage)
            #expect(uuidSet(stored) == [early.expectedUuid, late.expectedUuid],
                    "both erasures of S are not held as rows of their own")
            let folded = try await CorpusErasureStore(storage: receiver.storage).erasureStamp(sourceID: sourceS)
            #expect(folded == fixtureStamp(late), "the folded frontier is not the maximum")
        }
    }
}
