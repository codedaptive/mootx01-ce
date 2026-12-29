// CrossEncoderLane.swift — GeniusLocusKit
//
// What an estate holds for the cross encoder (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

/// What an estate holds for the cross encoder.
enum CrossEncoderLane: Sendable {
    /// The check failed (a `CrossEncoderStage.Reason` value).
    case off(reason: String)
    /// The check passed; nothing is loaded. `directory` is the checked model directory.
    case idle(directory: URL)
    /// A load is in flight (the Core AI load is asynchronous). A second
    /// rerank that arrives meanwhile awaits the same task, so exactly one
    /// cold load happens per load.
    case loading(Task<any PairScorer, any Error>, directory: URL, failures: Int)
    /// Loaded. `directory` is nil for a scorer a host or test registered,
    /// which has nothing to reload from and is never released. `inFlight`
    /// counts the reranks holding the scorer; a release waits for zero.
    case resident(scorer: any PairScorer, directory: URL?, lastUsed: Date, inFlight: Int)
    /// A load failed; no attempt before `retryAt`.
    case retrying(directory: URL, failures: Int, retryAt: Date)
}
