// MigrationPlanPayload.swift
//
// A migration plan the daemon offers (`MigrationPlan` in the Community
// contract). Its `id` is the only plan id `POST /api/lane/estate/migrate`
// accepts, while the latest estate read offers it. Every other key is dropped.

/// The plan's id, the estate it migrates, the two schema versions and what the
/// migration is expected to do.
struct MigrationPlanPayload: Codable, Equatable, Sendable {
    let id: String
    let estate: EstateSummaryPayload
    let sourceVersion: String
    let targetVersion: String
    let expectedEffect: String
}
