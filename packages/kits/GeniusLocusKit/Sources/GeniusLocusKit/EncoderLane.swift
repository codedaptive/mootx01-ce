// EncoderLane.swift — GeniusLocusKit

import CorpusKit
import FactExtractionKit
import Foundation

/// The lane an encoder serves.
public enum EncoderLane: String, Sendable, Equatable, CaseIterable {
    /// Interactive recall: query encoding and the applied rerank.
    case recall
    /// The bulk lanes: span and fact-vector encoding, whole-pool cross scoring.
    case bulk
}
