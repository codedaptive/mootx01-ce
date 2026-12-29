// StorageMaintenanceProgress.swift
//
// The progress event a `StorageMaintenance` pass emits at each phase.

import Foundation

/// A progress event emitted at the START of each phase.
public struct StorageMaintenanceProgress: Sendable, Equatable {
    /// The phase now beginning.
    public let phase: StorageMaintenancePhase
    /// Number of phases already completed (0-based progress numerator).
    public let completedPhases: Int
    /// Total phases the operation will run (constant 4 for SQLite).
    public let totalPhases: Int

    public init(phase: StorageMaintenancePhase, completedPhases: Int, totalPhases: Int) {
        self.phase = phase
        self.completedPhases = completedPhases
        self.totalPhases = totalPhases
    }
}
