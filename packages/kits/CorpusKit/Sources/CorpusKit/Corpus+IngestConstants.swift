// Corpus+IngestConstants.swift
//
// Retry budget, claim limit and stream ids of the Corpus ingest queue
// (overview: Corpus+IngestEnqueue.swift).

import QueueKit

public extension Corpus {

    // MARK: - Constants

    /// The bounded at-least-once retry budget for a single ingest. Corpus ingest
    /// is idempotent (content-addressed chunk ids), so an in-place retry is the
    /// spec-sanctioned consumer-retry pattern (QueueKit B-7 forbids the QUEUE
    /// auto-requeuing a half-applied job, not the CONSUMER retrying an idempotent
    /// op). 8 attempts outlast any realistic transient hiccup while bounding a
    /// permanently-failing job's cost.
    internal static var ingestMaxAttempts: Int { 8 }

    /// Most jobs one ingest or import drain pass claims. The drain loop repeats
    /// passes while work remains, so the backlog is still fully drained, but
    /// each pass lands its batch before the next claim: progress is visible
    /// every pass, a stopped process loses at most one pass of claimed jobs
    /// (reclaimed on restart), and memory holds one pass rather than a whole
    /// import queue. Same production bound as `CorpusContentEngine.contentDrainClaimLimit`;
    /// its test seam does not lower this one.
    static var ingestDrainClaimLimit: Int { 2048 }

    /// The encode stream id. One stream per encode
    /// drain; the queue.sqlite can host other streams (e.g. "dreaming") alongside
    /// without cross-contamination — each consumer drains only its own stream_id.
    static var encodeStreamID: StreamID { StreamID(rawValue: "encode") }

    /// The bulk-import stream id. Same durable queue.sqlite, same job wire
    /// format, DIFFERENT stream + DIFFERENT drainer: import jobs are claimed only
    /// by the import drain worker (`ingestBatchImport` — chunk + BM25, no
    /// embed/train). Daily-driving live captures stay on `"encode"` untouched.
    static var importStreamID: StreamID { StreamID(rawValue: "import") }
}
