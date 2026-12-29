// RecallFetched.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

/// Everything the compute stage reads, fetched once.
struct RecallFetched: Sendable {
    /// The cells this record holds.
    var needs: RecallNeeds
    /// The query sketch (compiled once: the Lane A engram is the corpus
    /// embedding of the query).
    var sketch: RecallQuerySketch
    /// Whether a lane exists to judge the question (a corpus and query text
    /// or a query engram): the locus lane then proposes nothing.
    var hasQueryIntent: Bool
    /// Recoverable read failures, in the order the reads ran.
    var degradedStages: [String] = []

    // MARK: Frame scan
    /// The frame scan's rows by event time, capped at frontierK; empty when
    /// the scan did not run or a question was asked.
    var locusSlice: [LocusKit.Drawer] = []
    /// The scan ran (no question, or a named scope under one).
    var scanRan = false
    /// The scan's sensitivity-withheld count (meaningful when `scanRan`).
    var scanWithheld = 0

    // MARK: Lanes (sorted by score, ties by content, capped)
    var bm25Hits: [RecallHit] = []
    var vectorHits: [RecallHit] = []
    var graphHits: [RecallHit] = []
    var denseHits: [RecallHit] = []
    /// The lexical read to its full depth: score and 1-based rank by id.
    var lexicalScoreByID: [String: Float] = [:]
    var lexicalRankByID: [String: Int] = [:]
    /// Every lane's 1-based position per id (`GLKRecallResult.laneRanks`).
    var laneRanks: [String: [String: Int]] = [:]
    /// The dense signals that voted for each id (explanation provenance).
    var denseSignalsByID: [String: [String]] = [:]
    /// Each voting dense provider's normalised cosine per id (developer log).
    var denseCosineBySignalByID: [String: [String: Float]] = [:]
    var denseLaneExplainerTag: String? = nil
    var denseDiscriminationFactor: Float = 1.0
    /// The query's embedding per dense signal (made once).
    var queryEmbeddings: [String: [Float]] = [:]
    /// Content of the tied rows the tie-break read (frame-admissible only).
    var tieContentByID: [String: String] = [:]

    // MARK: Merged rows and pool
    /// The lanes merged into one buffer (step 8): ids, source bits, the lane
    /// values, the lane ranks with the lexical rank to the lexical depth. The
    /// compute stage fills the remaining columns on a copy.
    var merged: RecallCandidateBuffer = RecallCandidateBuffer(capacity: 0)
    /// Distinct proposals the pool dropped at `recallPoolCeiling` (0 in
    /// normal use; nonzero only when the denial-of-service guard bound, which
    /// the fetch also logs).
    var poolCeilingDropped = 0
    /// The frame-admissible pool rows by id, at the frame's hydration.
    var drawerIndex: [String: LocusKit.Drawer] = [:]
    var poolLoadedIDs: Set<String> = []
    var poolLoadSucceeded = false
    /// The question's sensitivity-withheld count from the pool load (every
    /// lane's uncut ids, each once); 0 when the pool load failed.
    var poolWithheld = 0

    // MARK: Fills
    /// Stored engrams of the rows the Hamming lane did not list.
    var engramByID: [String: Engram] = [:]
    /// The dense back-fill per signal for the rows the dense lane left at 0.
    var denseFill: [(modelID: String, similarities: [String: Float])] = []
    /// The span encoder's query vector and the span rows by id.
    var spanQueryVector: [Float]? = nil
    var spanRowsByID: [String: [SpanRerankVector]] = [:]
    /// The span read (encode or rows) failed; the compute stage records
    /// `spanRerank` at the span step.
    var spanFailed = false
    /// Tournament ratings by id, and whether they were read.
    var ratingByID: [String: Float] = [:]
    var ratingsFetched = false
    /// Bodies by id: the `.full` pool's content, plus any late read.
    var bodyByID: [String: String] = [:]
    /// The estate's `chest_recall_diversity` preference value, and whether
    /// it was read.
    var chestDiversityPreference: String? = nil
    var preferenceFetched = false
    /// The dense signals that were dark for this question, with the reason
    /// the `glk.recall.dense_lane_dark` counter is tagged with. The compute
    /// stage emits them on every call, a cached record's included.
    var denseDarkSignals: [(reason: String, modelID: String)] = []

    /// A read failed or a lane reported a store error: this record must not
    /// serve another call.
    var transientFailure = false
    /// The reads THIS call made: reset when a cached record serves a call.
    var reads = RecallReadCounts()

    /// Name a failed CorpusKit tombstone read: `corpus.tombstones` is recorded
    /// once however many lanes failed on it, and the fetch is a transient failure.
    /// The Rust port's `note_tombstone_failure` does the same.
    mutating func noteTombstoneFailure() {
        if !degradedStages.contains("corpus.tombstones") {
            degradedStages.append("corpus.tombstones")
        }
        transientFailure = true
    }
}
