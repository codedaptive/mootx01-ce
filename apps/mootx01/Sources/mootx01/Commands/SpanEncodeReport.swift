// SpanEncodeReport.swift
//
// SpanEncodeReport: what the span-encode backfill did.

import MootFactExtractorActivation
import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import SubstrateKernel
import SynapseKit

/// What the backfill did.
enum SpanEncodeReport: Equatable {
    /// `encoder_models` has no active row: lexical-only estate.
    case noActiveModel
    /// An active row exists but the encoder could not be built (directory,
    /// vocab hash, or load); the reason is the one line the caller prints.
    case modelUnavailable(String)
    /// Drawers and span rows written, and how many drawers still owe spans
    /// (0 unless the batch cap stopped the loop).
    case encoded(drawers: Int, spans: Int, remaining: Int)
}
