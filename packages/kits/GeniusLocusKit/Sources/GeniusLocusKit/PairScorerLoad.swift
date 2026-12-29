// PairScorerLoad.swift — GeniusLocusKit
//
// The outcome of a pair-scorer request (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

/// The outcome of `pairScorer(profile:for:now:holding:lane:)`.
enum PairScorerLoad {
    /// The scorer, and whether this call loaded it.
    case loaded(scorer: any PairScorer, coldLoad: Bool)
    /// A `CrossEncoderStage.Reason` value.
    case unavailable(String)
}
