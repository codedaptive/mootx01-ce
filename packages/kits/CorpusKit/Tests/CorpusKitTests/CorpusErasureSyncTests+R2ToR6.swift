// Past 150 lines: erasure-sync cases R2 to R6 (unreadable stamps, the canonical UUID key form, text source ids), four tests, three of them argument tables; the suite's files follow the spec's numbering.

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
    // MARK: R2 (an unreadable chunk stamp is covered by the bounded scrub)

    /// R2: a held chunk of S whose stamp is unreadable (logical count or node
    /// past Int32, or a non-integer physical time) counts as covered by the
    /// bounded scrub, on each path that runs it, with an erasure at the same
    /// physical time. A readable chunk after the erasure keeps its text, so the
    /// scrub is still bounded.
    @Test(arguments: UnreadableChunkStamp.allCases, BoundedScrubPath.allCases)
    func r2UnreadableHeldChunkStampIsCovered(unreadable: UnreadableChunkStamp,
                                             path: BoundedScrubPath) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("r2", prefix: "corpus-erasure-")
            let physical = Self.millis(tExpunge)
            let erasure = HLC(physicalTime: physical, logicalCount: 0, nodeID: 1)
            let unreadableID = foreignID(1)
            var values = foreignChunk(id: unreadableID, source: sourceS, text: "unreadable stamp",
                                      stamp: HLC(physicalTime: physical, logicalCount: 0, nodeID: 1))
            switch unreadable {
            case .logicalPastInt32: values["logical_count"] = .int(Int64(Int32.max) + 1)
            case .nodePastInt32: values["node_id"] = .int(Int64(Int32.max) + 1)
            case .physicalNotInteger: values["physical_time"] = .text("late")
            }
            try await deliver("chunks", values, to: b.storage)
            let laterID = foreignID(2)
            let later = HLC(physicalTime: physical + 1_000_000, logicalCount: 0, nodeID: Self.deviceCNode)
            try await deliver("chunks", foreignChunk(id: laterID, source: sourceS, text: "after the erasure",
                                                     stamp: later), to: b.storage)
            let heldRow = try #require(try await chunkRow(b.storage, id: unreadableID))
            try #require(heldRow["text"] == .text("unreadable stamp"), "precondition: held with its text")
            try #require(stamp(of: heldRow) == nil, "precondition: the held stamp is unreadable")

            switch path {
            case .bundleStore:
                _ = try await BundleStore(storage: b.storage).scrubText(sourceID: sourceS, coveredBy: erasure)
            case .inboundErasure:
                try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: erasure), to: b.storage)
            case .expunge:
                // The readable chunk ahead of `now` is held too, so the expunge
                // stamp dominates it (R1); only the unreadable row is asserted.
                try await b.corpus.expunge(sourceID: sourceS, now: tExpunge)
            }

            let scrubbed = try #require(try await chunkRow(b.storage, id: unreadableID))
            #expect(isScrubbed(scrubbed), "an unreadable chunk stamp counts as covered (\(unreadable), \(path))")
            if path != .expunge {
                let kept = try #require(try await chunkRow(b.storage, id: laterID))
                #expect(kept["text"] == .text("after the erasure"), "a chunk after the erasure keeps its text")
                #expect(kept["content_hash"] == .blob(Self.foreignHash))
            }
        }
    }

    // MARK: R4 (only the canonical UUID text form is a key)

    /// R4: a key is the typed UUID or its canonical 36-character hyphenated
    /// text in either case. An erasure row whose `id` is the right UUID in
    /// braced, simple (no hyphens) or `urn:uuid:` spelling is refused with
    /// `StorageError.constraintViolation`, writing nothing. A chunk whose `id`
    /// is text in such a spelling is refused the same way before write-once is
    /// read, whether or not a chunk with that UUID is held, and adds no row
    /// (forwarded, it would store a non-UUID in `chunks.id`). A chunk keyed by
    /// the canonical text in upper or lower case is written.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func r4NonCanonicalUUIDTextIsNotAKey(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("r4", prefix: "corpus-erasure-")
            let valid = Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: Self.millis(tExpunge),
                                                               logicalCount: 0, nodeID: 1))
            let validKey = try #require(rowUUID(valid["id"]))
            for spelling in Self.nonCanonicalSpellings(of: validKey.uuidString) {
                var values = valid
                values["id"] = .text(spelling)
                let error = await thrownError {
                    try await deliver("corpus_erasures", values, to: b.storage, via: delivery)
                }
                #expect(isConstraintViolation(error),
                        "an erasure id spelled \(spelling) is refused, got \(String(describing: error))")
            }
            #expect(try await erasureRows(b.storage).isEmpty, "a refused erasure row writes nothing")

            let heldID = foreignID(1)
            let stampT = HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode)
            try await deliver("chunks", foreignChunk(id: heldID, source: sourceT, text: "held under the canonical key",
                                                     stamp: stampT), to: b.storage)
            // The row count is read with `count`, which decodes no id: a
            // forwarded non-canonical id would sit in the UUID column, and a
            // full row read would throw `corruptStoredValue` on it.
            func chunkCount() async throws -> Int {
                try await b.storage.rowStore.count(table: "chunks", where: nil)
            }
            let notHeldID = foreignID(2)
            for (id, held) in [(heldID, "held"), (notHeldID, "not held")] {
                for (index, spelling) in Self.nonCanonicalSpellings(of: id.uuidString).enumerated() {
                    var values = foreignChunk(id: id, source: sourceT, text: "spelling \(index)", stamp: stampT)
                    values["id"] = .text(spelling)
                    let before = try await chunkCount()
                    let error = await thrownError {
                        try await deliver("chunks", values, to: b.storage, via: delivery)
                    }
                    #expect(isConstraintViolation(error),
                            "a chunk keyed \(spelling) (\(held)) is refused, got \(String(describing: error))")
                    #expect(try await chunkCount() == before, "a refused chunk keyed \(spelling) adds no row")
                }
            }
            let kept = try await chunkRow(b.storage, id: heldID)
            #expect(kept?["text"] == .text("held under the canonical key"), "the held chunk is unchanged")
            #expect(try await chunkRow(b.storage, id: notHeldID) == nil, "no chunk is written under a refused id")

            for (index, text) in [foreignID(3).uuidString.uppercased(), foreignID(4).uuidString.lowercased()]
                .enumerated() {
                var values = foreignChunk(id: foreignID(index + 3), source: sourceT,
                                          text: "canonical \(index)", stamp: stampT)
                values["id"] = .text(text)
                let before = try await chunkCount()
                try await deliver("chunks", values, to: b.storage, via: delivery)
                #expect(try await chunkCount() == before + 1, "a chunk keyed \(text) is written")
                let written = try await chunkRow(b.storage, id: foreignID(index + 3))
                #expect(written?["text"] == .text("canonical \(index)"), "a chunk keyed \(text) reads back")
            }
        }
    }

    // MARK: R5 (an unreadable held erasure stamp is an error)

    /// R5: a held erasure row whose stamp cannot be read (here logical_count
    /// past Int32, written past the seam) is an error, never "no erasure":
    /// `erasureStamp(sourceID:)` throws an operational backend error, and an inbound
    /// chunk of that source throws and writes nothing.
    @Test func r5UnreadableHeldErasureStampIsAnError() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("r5", prefix: "corpus-erasure-")
            var values = Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: Self.millis(tExpunge),
                                                                logicalCount: 0, nodeID: 1))
            values["logical_count"] = .int(Int64(Int32.max) + 1)
            _ = try await b.storage.rowStore.insert(table: "corpus_erasures", values: values)

            let readError = await thrownError {
                _ = try await CorpusErasureStore(storage: b.storage).erasureStamp(sourceID: sourceS)
            }
            #expect(isDecodingFailure(readError), "got \(String(describing: readError))")

            let id = foreignID(1)
            let writeError = await thrownError {
                try await deliver("chunks", foreignChunk(id: id, source: sourceS, text: "copy from C",
                                                         stamp: HLC(physicalTime: Self.millis(tIngest),
                                                                    logicalCount: 0, nodeID: Self.deviceCNode)),
                                  to: b.storage)
            }
            #expect(isDecodingFailure(writeError), "got \(String(describing: writeError))")
            #expect(try await chunkRow(b.storage, id: id) == nil, "a chunk whose erasure is unreadable is not written")
        }
    }

    // MARK: R6 (an inbound chunk's source_id must be text)

    /// R6: an inbound chunk (an id not held) whose `source_id` is missing,
    /// NULL, an integer or a blob is refused with
    /// `StorageError.constraintViolation` and nothing is written, so a
    /// non-text source cannot reach a TEXT column as a coerced string and
    /// slip past the erasure lookup.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func r6ChunkWithoutTextSourceIsRefused(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("r6", prefix: "corpus-erasure-")
            // S is erased on B, so a source of 7 coerced to "7" would not be
            // the only escape: any non-text source skips the erasure lookup.
            try await deliver("corpus_erasures",
                              Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: Self.millis(tExpunge),
                                                                     logicalCount: 0, nodeID: 1)),
                              to: b.storage)
            let sources: [(String, TypedValue?)] = [
                ("absent", nil), ("NULL", .null), ("an integer", .int(7)),
                ("a blob", .blob(Data(sourceS.utf8)))
            ]
            for (index, (name, source)) in sources.enumerated() {
                let id = foreignID(index + 1)
                var values = foreignChunk(id: id, source: sourceS, text: "source \(name)",
                                          stamp: HLC(physicalTime: Self.millis(tIngest), logicalCount: 0,
                                                     nodeID: Self.deviceCNode))
                values["source_id"] = source
                let error = await thrownError {
                    try await deliver("chunks", values, to: b.storage, via: delivery)
                }
                #expect(isConstraintViolation(error),
                        "a chunk with \(name) source_id is refused, got \(String(describing: error))")
                #expect(try await chunkRow(b.storage, id: id) == nil, "a refused chunk writes nothing (\(name))")
            }
        }
    }
}
