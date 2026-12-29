// PreciseRecallTests+Ranking.swift
//
// PreciseRecallTests over the recorded estates: the target ranks first, the
// bounded reduce and every composition keep it, survivors are late-hydrated,
// and the pool is clamped to the limit (CK-PR-1 to CK-PR-6).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// The instant every recorded recall runs at; the replayed reads answer the
/// same recording for any instant.
private let rankingNow = Date(timeIntervalSince1970: 1_700_000_000)

extension PreciseRecallTests {

    // CK-PR-1: the discriminating number. Three near-duplicate drawers
    // share every word and the same sentence frame; only the figure
    // differs. The query names "46". PreciseRecall must rank the drawer
    // carrying 46 first — found@1 on a set where coarse ranking alone
    // cannot discriminate.
    @Test("the drawer with the queried number ranks first")
    func queriedNumberRanksFirst() async throws {
        try await withSharedCognitionLock {
            let snapshot = try GLKRecallRecording.snapshot("indemnity")
            let target = snapshot.ids[1]   // the 46-million drawer

            let matches = try await PreciseRecall.run(
                reads: await snapshot.makeReads(), handle: makeTestHandle(),
                query: "the war indemnity was 46 million marks",
                filter: .unconfirmed, limit: 10, pool: 30, now: rankingNow)

            #expect(!matches.isEmpty, "the coarse grab must surface candidates")
            // found@1: the distinctive-number target is rank 1.
            #expect(matches.first?.id == target,
                    "the drawer carrying the queried figure 46 must rank first")
            // Recall is held: the target is in the returned set (found@10).
            #expect(matches.contains { $0.id == target })
        }
    }

    // CK-PR-2: the bounded reduce never drops the target out of the pool.
    // Even at limit 1, the single returned match is the precise target —
    // the reduce re-orders, it does not prune the right answer away.
    @Test("limit 1 returns the precise target, not a distractor")
    func boundedReduceKeepsTarget() async throws {
        try await withSharedCognitionLock {
            let snapshot = try GLKRecallRecording.snapshot("revenue")
            let target = snapshot.ids[1]

            let matches = try await PreciseRecall.run(
                reads: await snapshot.makeReads(), handle: makeTestHandle(),
                query: "Helsinki division revenue 46 million",
                filter: .unconfirmed, limit: 1, pool: 30, now: rankingNow)

            #expect(matches.count == 1)
            #expect(matches.first?.id == target)
        }
    }

    // CK-PR-4: a NAMED composition ranks the planted target. The
    // hamming+tokenExact composition (dense closeness + exact numeric match)
    // must surface the 46-million drawer first over its look-alikes,
    // exercising the ablation selector through the real recipe.
    @Test("a named composition ranks the planted target first")
    func namedCompositionRanksTarget() async throws {
        try await withSharedCognitionLock {
            let snapshot = try GLKRecallRecording.snapshot("indemnity")
            let target = snapshot.ids[1]

            let matches = try await PreciseRecall.run(
                reads: await snapshot.makeReads(), handle: makeTestHandle(),
                query: "the war indemnity was 46 million marks",
                filter: .unconfirmed, limit: 10, pool: 30,
                composition: "hamming+tokenExact", now: rankingNow)

            #expect(!matches.isEmpty)
            #expect(matches.first?.id == target,
                    "hamming+tokenExact must rank the queried-figure drawer first")
        }
    }

    // CK-PR-5: every grid composition is runnable through the recipe and keeps
    // the target in the bounded set (recall held for all compositions — the
    // ablation never silently drops the answer). None is pre-judged here; this
    // only asserts each composition RUNS and preserves recall.
    @Test("every grid composition runs and keeps the target in the returned set")
    func everyCompositionRunsAndHoldsRecall() async throws {
        try await withSharedCognitionLock {
            let snapshot = try GLKRecallRecording.snapshot("revenue")
            let target = snapshot.ids[1]
            for name in NeuronKit.CompositionGrid.names {
                let matches = try await PreciseRecall.run(
                    reads: await snapshot.makeReads(), handle: makeTestHandle(),
                    query: "Helsinki division revenue 46 million",
                    filter: .unconfirmed, limit: 10, pool: 30, composition: name, now: rankingNow)
                #expect(matches.contains { $0.id == target },
                        "composition '\(name)' must hold the target in the bounded set")
            }
        }
    }

    // CK-PR-6: DENSE-FIRST late hydration (steps 3+4). The pool is fetched
    // body-free (`.bitmapOnly`), so the returned matches' content can only be
    // non-empty if the narrow-then-hydrate reduce late-hydrated the survivors
    // through the GLK hydration capability. Assert the returned target carries
    // its real body — proving the body was read late, for the survivor, and the
    // recipe output still serializes content (PreciseMatch shape preserved).
    @Test("returned survivors carry their late-hydrated content")
    func returnedSurvivorsAreLateHydrated() async throws {
        try await withSharedCognitionLock {
            let body = "the war indemnity imposed by the treaty was 46 million gold marks"
            let snapshot = try GLKRecallRecording.snapshot("indemnity")
            let target = snapshot.ids[1]

            let matches = try await PreciseRecall.run(
                reads: await snapshot.makeReads(), handle: makeTestHandle(),
                query: "the war indemnity was 46 million marks",
                filter: .unconfirmed, limit: 10, pool: 30, now: rankingNow)

            let targetMatch = matches.first { $0.id == target }
            #expect(targetMatch != nil, "the target must be returned")
            // The body-free pool carried empty content; this content is present
            // only because the survivor was late-hydrated.
            #expect(targetMatch?.content == body,
                    "the returned survivor must carry its late-hydrated body")
        }
    }

    // CK-PR-3: pool is clamped to be at least `limit` — a caller asking for
    // more than the pool still gets a non-shrunk, ranked set.
    @Test("pool is clamped to at least limit")
    func poolClampedToLimit() async throws {
        try await withSharedCognitionLock {
            // The bridge snapshot: three drawers, 200, 350 and 90 metres.
            let snapshot = try GLKRecallRecording.snapshot("bridge")
            // pool below limit: clamp must lift it so the reduce returns the
            // full available set rather than truncating to the tiny pool. The
            // recording holds only the clamped request (limit 5), so an
            // unclamped pool-1 request would not be answered.
            let matches = try await PreciseRecall.run(
                reads: await snapshot.makeReads(), handle: makeTestHandle(),
                query: "the bridge was 350 metres long",
                filter: .unconfirmed, limit: 5, pool: 1, now: rankingNow)

            #expect(matches.count >= 1, "clamped pool still returns ranked matches")
        }
    }
}
