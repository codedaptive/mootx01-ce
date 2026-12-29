// RecallReadCounts.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

/// The reads one union-best recall made, counted at their call sites: the
/// read-count contract, each counter at the read it names.
struct RecallReadCounts: Equatable, Sendable {
    /// `estate.recall(frame, now:)` scans.
    var frameScans = 0
    /// `bm25TopKBySource` reads.
    var lexicalReads = 0
    /// `findNearest` reads (Hamming lane and fingerprint lane).
    var binaryNearestReads = 0
    /// Dense nearest and farthest per-signal reads.
    var denseNearestReads = 0
    /// `embedQueryPerSignal` calls.
    var queryEmbeddings = 0
    /// `activeTunnelsFrom(drawerIds:)` batched reads.
    var tunnelReads = 0
    /// Frame-matched loads of graph neighbours.
    var graphNeighbourLoads = 0
    /// Frame-matched `.full` loads of tied rows for the content tie-break.
    var tieContentLoads = 0
    /// Frame-matched loads of the pool.
    var poolLoads = 0
    /// Rows the frame-matched loads were asked for (pool, tie content and
    /// graph neighbours together).
    var rowsLoaded = 0
    /// `hydrateBodies` calls.
    var bodyReads = 0
    /// Batched engram reads (`VectorStore.vectors(forItemIDs:)`, index 0).
    var engramBatchReads = 0
    /// Per-id vector point reads (`getVector`). The recall makes none: the
    /// back-fill reads every engram in one batch (the contract's zero).
    var perIDVectorReads = 0
    /// Dense back-fill calls and the signals each read in one payload batch.
    var denseFillCalls = 0
    var denseFillSignalBatches = 0
    /// Per-id payload point reads in the dense back-fill. The recall makes
    /// none: every signal reads its payloads in one batch (the contract's zero).
    var perIDPayloadReads = 0
    /// Span-row reads (`spanVectors(itemIDs:modelID:)`) and query encodes.
    var spanRowReads = 0
    var spanQueryEncodes = 0
    /// `recallRatings(ids:)` reads.
    var ratingReads = 0
    /// Preferences-table reads for the chest-diversity preference.
    var preferenceReads = 0
}
