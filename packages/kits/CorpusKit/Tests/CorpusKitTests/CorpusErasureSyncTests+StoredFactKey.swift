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
    // MARK: S-211 stored fact key (a row's key is its own source and stamp)

    /// Every stored `corpus_erasures` row is checked against its own source and
    /// full-width stamp: its `id` must be `erasureUUID(for: source_id, stamp:)`,
    /// as a typed UUID or as canonical hyphenated text in either letter case.
    /// A well-typed key of another source or stamp, a non-canonical spelling
    /// (braced, simple, `urn:uuid:`), a non-UUID id, a non-text source and an
    /// out-of-range stamp are each refused with `StorageError.backendUnavailable`
    /// by every read that reaches the row: `erasureStamp` and the same-source
    /// reads, `allErasures` for every row, the inbound chunk gate, `recordErasure`
    /// (before any insert), and the unseeded `Corpus` open. A valid row opens,
    /// folds to the maximum stamp and keeps one row per distinct fact. InMemory
    /// holds each key as written, so the text spellings reach the read unnormalised.
    /// Chunk checks call the inbound seam directly, not a sync transport.
    @Test(arguments: storedKeyCases())
    func storedErasureFactKeyMustMatchOwnSourceAndStamp(keyCase: StoredKeyCase) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            try await checkStoredKey(keyCase)
        }
    }

    /// Requested-key occupancy: a valid older fact of S is held, and a corrupt
    /// row sits at the requested key `erasureUUID(S, requested)`, its stored
    /// source T (text) or not text. The frontier read for S still succeeds at
    /// the older fact, because the corrupt row is not under S. Then
    /// `recordErasure(S, requested)` must refuse with the operational error:
    /// the occupied key is validated, never taken as a valid duplicate, and no
    /// row changes. The older fact ensures a missing key check cannot fail merely
    /// because the source frontier is absent.
    @Test(arguments: OccupiedKeyCorruption.allCases)
    func storedErasureRequestedKeyMustValidateOccupiedRow(corruption: OccupiedKeyCorruption) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let estate = try await makeEstate(on: .inMemory, "occupied-\(corruption.rawValue)")
            let older = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1)
            let requested = HLC(physicalTime: Self.millis(Self.tAhead), logicalCount: 0, nodeID: 1)
            let foreign = HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode)
            _ = try await estate.rowStore.insert(table: "corpus_erasures",
                                                 values: Self.erasureRow(source: sourceS, stamp: older))

            var occupant = Self.erasureRow(source: sourceT, stamp: foreign)
            occupant["id"] = .uuid(CorpusErasureStore.erasureUUID(for: sourceS, stamp: requested))
            if corruption == .nonTextSource {
                occupant["source_id"] = .int(7)
            }
            _ = try await estate.rowStore.insert(table: "corpus_erasures", values: occupant)

            let store = CorpusErasureStore(storage: estate)
            #expect(try await store.erasureStamp(sourceID: sourceS) == older,
                    "\(corruption): the frontier read for S succeeds at the older fact")
            let before = try await erasureRows(estate).map { $0.values }
            try #require(before.count == 2, "\(corruption): precondition: the older fact and the occupant")

            let refused = await thrownError {
                _ = try await store.recordErasure(sourceID: sourceS, stamp: requested)
            }
            #expect(isDecodingFailure(refused),
                    "\(corruption): the occupied requested key is refused, got \(String(describing: refused))")
            let after = try await erasureRows(estate).map { $0.values }
            #expect(after == before, "\(corruption): no row changes")
        }
    }
}
