// MigrationPlanData.swift
// Plain carrier of one MigrationPlan across actor boundaries, without JSONValue (CORE-03).

/// Data for one migration plan — maps to `MigrationPlan` in the contract.
public struct MigrationPlanData: Sendable {
    public let id: String              // plan UUID
    public let estate: EstateSummaryData
    public let sourceVersion: String
    public let targetVersion: String
    public let expectedEffect: String

    public init(
        id: String, estate: EstateSummaryData, sourceVersion: String,
        targetVersion: String, expectedEffect: String
    ) {
        self.id = id; self.estate = estate; self.sourceVersion = sourceVersion
        self.targetVersion = targetVersion; self.expectedEffect = expectedEffect
    }
}
