// MaintenanceCategories.swift
//
// The scan categories a maintenance cycle runs, beside the seams in MaintenanceSeams.swift.

import Foundation
import GeniusLocusKit

// MARK: - Cycle categories

/// Which scan categories one maintenance cycle runs. The three standing
/// signals (`maintenance-daemon`, `decay-sweep`, `by-reference-validity`)
/// each drive one category on their own cadence; the audit-chain monitor,
/// the forbidden-combination scan (invariant I-3), the QID-pending retry and
/// the diary entry run on every cycle regardless.
/// An unselected category is handed an empty input to the decision core,
/// so it emits nothing. The tombstone and byReference seams are read only
/// when selected; both active-drawer reads run on every cycle.
public struct MaintenanceCategories: OptionSet, Sendable {
    public let rawValue: Int
    /// Creates a category set from its raw bits.
    public init(rawValue: Int) { self.rawValue = rawValue }
    /// Tombstoned drawers past the expunge grace window.
    public static let tombstone = MaintenanceCategories(rawValue: 1 << 0)
    /// Active drawers past the decay window.
    public static let decay = MaintenanceCategories(rawValue: 1 << 1)
    /// LearnedReference rows whose source drift is at or above threshold.
    public static let byReference = MaintenanceCategories(rawValue: 1 << 2)
    /// Every category — what `pump(now:)` and `triggerMaintenanceCycle(now:)` run.
    public static let all: MaintenanceCategories = [.tombstone, .decay, .byReference]
}
