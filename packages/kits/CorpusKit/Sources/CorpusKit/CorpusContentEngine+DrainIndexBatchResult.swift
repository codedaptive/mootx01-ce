// CorpusContentEngine+DrainIndexBatchResult.swift
//
// `DrainIndexBatchResult`: the assembled output of one parallel queue drain batch.

import Foundation
import QueueKit

extension CorpusContentEngine {
    /// Assembled output of `drainIndexBatch`: everything `drainClaimedBatch`
    /// (CorpusContentEngine+QueueClaimedBatch.swift) needs to call
    /// `commitQueueBatch` and `queue.reply`. Its producer is `drainIndexBatch`
    /// (CorpusContentEngine+DrainIndexBatch.swift).
    struct DrainIndexBatchResult {
        var completions: [(jobID: JobID, status: ObservationStatus)]
        var checkpoints: [CorpusIndexState]
        var countsUpdates: [(contentID: String, revision: Int64, digest: String, text: String)]
        var encodedIDs: [String]
        let batchNow: Date
        /// Jobs the store was too busy to attempt. They are neither indexed nor
        /// replied; `drainClaimedBatch` returns them to the pending frontier
        /// after the batch's own replies land.
        var deferredBusy: [JobID] = []
    }
}
