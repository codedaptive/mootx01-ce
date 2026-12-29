// ActionOutcomeMatrix.swift
//
// Action-outcome matrix per cookbook § 6.5.
//
// Tracks the observed success rate of each (action_kind, outcome_category)
// pair as the substrate's reinforcement signal for the Proposal flow and
// ActuatorKit. Cells accumulate counts; lookup returns success rate over
// total observations together with the last-update HLC.
//
//   action_outcome[a, o] = (success_count[a,o],
//                           total_count[a,o],
//                           last_update_hlc[a,o])
//
// Bitmap fields referenced (SUBSTRATEML_INTERFACE.md, ActionOutcomeKey):
//   o07 action_kind        — 6 bits, action enumerated against actuator
//                            allowlist (§ 14.2).
//   o08 outcome_category   — 6 bits, outcome enumerated
//                            {resolved, partial, persisted, regressed,
//                             timed_out, not_attempted, plus growth}.
//
// Decay: action_outcome HAS decay (cookbook § 6.8 table). Half-life:
// 365 days (per DecayHalfLives.swift's per-matrix half-life table).
// Decay applied lazily by the dreaming daemon via MatrixDecay.swift.
//
// Storage estimate: 64 actions × 64 outcomes × 16 bytes = 64 KiB at
// full saturation; typical estates populate < 5% of cells.
//
// Used by:
//   § 6.5   Action-outcome matrix definition (this file)
//   § 11.9  Outcome-aware Proposal scoring
//   § 14    ActuatorKit outcome reporting
//   § 15    Dreaming daemon rule 12 (close-the-loop update)

import Foundation
import SubstrateTypes

public struct ActionOutcomeMatrix: Sendable {
    public private(set) var cells: [ActionOutcomeKey: ActionOutcomeCell] = [:]

    public init() {}

    /// Record one (action, outcome) observation at HLC.
    public mutating func observe(action: UInt8,
                                 outcome: UInt8,
                                 success: Bool,
                                 at hlc: HLC) {
        let key = ActionOutcomeKey(actionKind: action, outcomeCategory: outcome)
        var cell = cells[key] ?? ActionOutcomeCell(lastUpdateHLC: hlc)
        cell.totalCount &+= 1
        if success { cell.successCount &+= 1 }
        cell.lastUpdateHLC = hlc
        cells[key] = cell
    }

    public func successRate(action: UInt8, outcome: UInt8) -> Float32? {
        let key = ActionOutcomeKey(actionKind: action, outcomeCategory: outcome)
        guard let cell = cells[key], cell.totalCount > 0 else { return nil }
        return cell.successRate
    }

    public func observationCount(action: UInt8, outcome: UInt8) -> UInt32 {
        let key = ActionOutcomeKey(actionKind: action, outcomeCategory: outcome)
        return cells[key]?.totalCount ?? 0
    }
}
