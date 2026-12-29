// Substrate+Recall.swift
//
// `Substrate.recall`, the read-only verb (cookbook § 10.6).

import Foundation
import SubstrateTypes

extension Substrate {
    // ============================================================
    // § 10.6 — recall (read-only)
    // ============================================================

    /// Filter rows by an arbitrary predicate. Production code uses
    /// the bit-slice tensor (§ 4.1); this reference uses the
    /// in-memory dict. Recall never mutates; no audit row.
    ///
    /// - Parameter ts: Caller-supplied epoch seconds for telemetry.
    ///   Defaults to 0.0; pass `Date().timeIntervalSince1970` at the
    ///   verb boundary. Never read a clock inside this method.
    public func recall(matching predicate: (Row) -> Bool,
                        asOf hlc: HLC? = nil,
                        ts: Double = 0.0) -> [Row] {
        let candidates: [Row]
        if let cutoff = hlc {
            // asOf reconstruction is the audit-log projection
            // (§ 5.3). This reference returns the current row of every row
            // with at least one event at or before the cutoff. It does not
            // rebuild each row's state as of the cutoff.
            let eventsByRow = Dictionary(grouping: auditEvents.filter { $0.hlc <= cutoff },
                                          by: { $0.rowId })
            candidates = rows.values.compactMap { row -> Row? in
                guard !(eventsByRow[row.id]?.isEmpty ?? true) else { return nil }
                return row
            }
        } else {
            candidates = Array(rows.values)
        }
        let result = candidates.filter(predicate)

        // Telemetry — off-path cost: single atomic load + branch.
        // Emitted after filtering so result_count is accurate.
        emitVerbRecallCount(resultCount: result.count, ts: ts)

        return result
    }
}
