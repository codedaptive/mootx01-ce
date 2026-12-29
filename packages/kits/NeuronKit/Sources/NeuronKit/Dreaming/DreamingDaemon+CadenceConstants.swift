// DreamingDaemon+CadenceConstants.swift
//
// The REM cadence defaults and THETA cap of `DreamingDaemon` (DreamingDaemon.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

extension DreamingDaemon {
    // MARK: - Cadence constants (§ 12.6 defaults)

    /// Maximum used-drawer set size for THETA pair enumeration.
    ///
    /// An uncapped N-drawer set produces N×(N-1)/2 pairs, which is O(N²) in
    /// memory and CPU. At 200 the worst case is 19 900 pairs — comparable to a
    /// busy ALPHA cycle and well within memory budget. Drawers beyond the cap
    /// are sorted away deterministically (sorted → first 200 lexicographically).
    public static let thetaUsedDrawerCap: Int = 200

    /// THETA cadence: 24 h in seconds (daily default).
    public static let thetaCadenceSecs: TimeInterval = 86_400
    /// BETA cadence: 7 days in seconds (weekly default).
    public static let betaCadenceSecs: TimeInterval = 604_800
    /// OMEGA cadence: 14 days in seconds (biweekly default).
    public static let omegaCadenceSecs: TimeInterval = 1_209_600
}
