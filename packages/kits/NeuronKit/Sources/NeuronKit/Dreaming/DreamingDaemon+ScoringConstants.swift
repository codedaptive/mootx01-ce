// DreamingDaemon+ScoringConstants.swift
//
// The scoring constants of `DreamingDaemon` (DreamingDaemon.swift), forwarded from `DreamingDecision`.

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

extension DreamingDaemon {
    // MARK: - Scoring constants

    /// InfoNCE softmax temperature for the contrastive score (step 3).
    /// Lower temperature sharpens the separation between a high-reward
    /// candidate and the negative baseline. 0.2 gives a comfortable
    /// margin around the 0.7 `minConfidence` default: a fully-used
    /// candidate scores ≈ 0.88 and a fully-unused one ≈ 0.05.
    /// Defined in `DreamingDecision`.
    static let temperature: Double = DreamingDecision.temperature

    /// EWC++ retention factor (step 4). A consolidated confidence from an
    /// earlier cycle decays by at most this factor per cycle in the absence
    /// of fresh evidence, rather than being overwritten by a low fresh
    /// score. This is a bounded approximation: prior associations are not
    /// catastrophically overwritten, without the full Fisher-matrix
    /// machinery. 0.9 keeps a consolidated 0.88 above the 0.7 gate for
    /// several barren cycles before it lapses. Defined in `DreamingDecision`.
    static let ewcRetention: Float = DreamingDecision.ewcRetention
}
