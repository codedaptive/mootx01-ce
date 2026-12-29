// DecayHalfLives.swift
//
// Part of matrix decay; the overview is in MatrixDecay.swift.

import Foundation
import SubstrateTypes
import IntellectusLib

// MARK: - Recommended half-lives (cookbook § 6.8 table)
//
// These constants are illustrative; the actual half-lives live in
// the manifest under `decay_half_lives.<matrix_name>` and can be
// tuned per-estate via the manifest (`decay_half_lives`); the daily decay
// pass that applies them is dreaming-daemon Rule 12 (cookbook § 15.1 rule 12).

public enum DecayHalfLives {
    public static let fieldPresenceSeconds:      Double = 90 * 86400
    public static let correlationSeconds:        Double = 180 * 86400
    public static let coActivationSeconds:       Double = 60 * 86400
    public static let temporalCausalitySeconds:  Double = 30 * 86400
    public static let actionOutcomesSeconds:     Double = 365 * 86400
    public static let calibrationSeconds:        Double = 730 * 86400
    public static let wRankingSeconds:           Double = 90 * 86400
}
