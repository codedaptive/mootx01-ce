// PreciseRecallTests+Manifest.swift
//
// PreciseRecallTests on the provisioned recall-tuning manifest: a provisioned
// mmr_lambda changes text+mmr ordering (CK-PR-8), and an absent manifest
// matches the default one (CK-PR-9).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

/// The instant every recorded recall runs at; the replayed reads answer the
/// same recording for any instant.
private let manifestNow = Date(timeIntervalSince1970: 1_700_000_000)

extension PreciseRecallTests {

    // CK-PR-8: provisioned non-default mmr_lambda wires through to the
    // composition and changes ordering on a text+mmr run.
    //
    // The recorded estate holds two groups of drawers: a HIGH-SIMILARITY
    // cluster (very similar wording — high cosine similarity, low MMR
    // diversity value) and a LOW-SIMILARITY drawer that uses different
    // vocabulary but mentions the query term. MMR with a LOW lambda (λ≈0.0 →
    // pure diversity) pushes the high-similarity cluster aside and surfaces the
    // diverse outlier. A HIGH lambda (λ=1.0 → pure relevance) keeps the
    // most-similar hit first.
    //
    // "text+mmr" runs twice over the same recorded estate:
    //   (a) `berlin-default`: no manifest provisioned → default λ=0.7
    //   (b) `berlin-diversity`: the same estate after GLK provisioned
    //       mmrLambda=0.01 (diversity-dominant); its recorded tuning is what
    //       GLK's provisionedRecallTuning returned
    // The diversity-dominant run must change which item ranks second, proving
    // the provisioned manifest flows through PreciseRecall.run into
    // CompositionGrid.named(_:applyingTuning:).
    //
    // NOTE: this test exercises ordering change, not absolute rank-1 identity,
    // because the text+mmr formula uses both text similarity and diversity:
    // at λ=0.01 the second position changes from the next most-similar clone
    // to the diverse outlier — a measurable ordering delta.
    @Test("provisioned mmr_lambda wires through and changes text+mmr ordering")
    func provisionedMmrLambdaChangesOrdering() async throws {
        try await withSharedCognitionLock {
            let defaultSnapshot = try GLKRecallRecording.snapshot("berlin-default")
            let diverseSnapshot = try GLKRecallRecording.snapshot("berlin-diversity")
            // ids[3] is the diverse outlier,
            // "berlin quarterly earnings totalled forty-two million".
            let outlierID = defaultSnapshot.ids[3]

            // (a) Default manifest (λ=0.7, relevance-dominant): run text+mmr.
            let defaultMatches = try await PreciseRecall.run(
                reads: await defaultSnapshot.makeReads(), handle: makeTestHandle(),
                query: "Berlin division 42 million",
                filter: .unconfirmed, limit: 4, pool: 30,
                composition: "text+mmr", now: manifestNow)

            // (b) mmrLambda=0.01 provisioned (pure diversity). The diverse
            // outlier must be ranked HIGHER than under the default (it may
            // appear at rank 2 when the cluster dominates rank 1 regardless of λ).
            let diverseMatches = try await PreciseRecall.run(
                reads: await diverseSnapshot.makeReads(), handle: makeTestHandle(),
                query: "Berlin division 42 million",
                filter: .unconfirmed, limit: 4, pool: 30,
                composition: "text+mmr", now: manifestNow)

            // At pure-diversity λ the outlier ranks higher than under default.
            let defaultOutlierRank = defaultMatches.firstIndex { $0.id == outlierID }
            let diverseOutlierRank  = diverseMatches.firstIndex  { $0.id == outlierID }

            #expect(defaultOutlierRank != nil,
                    "outlier must appear in default run (recall gate)")
            #expect(diverseOutlierRank != nil,
                    "outlier must appear in diversity run (recall gate)")
            #expect(
                (diverseOutlierRank ?? Int.max) < (defaultOutlierRank ?? Int.max),
                "pure-diversity manifest must push the outlier to a higher rank than relevance-dominant default (diverse rank \(String(describing: diverseOutlierRank)), default rank \(String(describing: defaultOutlierRank)))")
        }
    }

    // CK-PR-9: absent manifest (never provisioned) is byte-identical to the
    // default manifest path. Running PreciseRecall.run on an estate with no
    // provisioned recall_tuning must produce the same matches and in the same
    // order as running with the default manifest explicitly provisioned.
    //
    // This pins the guarantee that the W4 consumption wire has no observable
    // effect on unprovisioned estates.
    @Test("absent manifest produces byte-identical results to default manifest")
    func absentManifestIsByteIdenticalToDefault() async throws {
        try await withSharedCognitionLock {
            // Two recordings of two real estates seeded with the same content:
            // `indemnity` was never provisioned; `indemnity-explicit-default`
            // had the explicit .default manifest provisioned. Each carries the
            // pool and tuning its own GLK estate returned. Their returned
            // content must be in identical order.
            let snapshotA = try GLKRecallRecording.snapshot("indemnity")
            let snapshotB = try GLKRecallRecording.snapshot("indemnity-explicit-default")

            let query = "the war indemnity was 46 million marks"
            let matchesA = try await PreciseRecall.run(
                reads: await snapshotA.makeReads(), handle: makeTestHandle(),
                query: query, filter: .unconfirmed, limit: 10, pool: 30,
                composition: "text+mmr", now: manifestNow)
            let matchesB = try await PreciseRecall.run(
                reads: await snapshotB.makeReads(), handle: makeTestHandle(),
                query: query, filter: .unconfirmed, limit: 10, pool: 30,
                composition: "text+mmr", now: manifestNow)

            // Same number of matches (recall parity).
            #expect(matchesA.count == matchesB.count,
                    "absent and explicit-default manifests must produce the same match count")
            // Same content in the same rank order. IDs cannot be compared across
            // two different estates (each capture gets a unique UUID), so content
            // is the position-independent parity signal: same content at same
            // rank means the two paths produce the same ordering.
            for (index, (a, b)) in zip(matchesA, matchesB).enumerated() {
                #expect(a.content == b.content,
                        "absent and explicit-default manifests must rank the same content at position \(index) (got '\(a.content.prefix(40))' vs '\(b.content.prefix(40))')")
            }
        }
    }
}
