import Foundation

extension MigrationRanking.DisqualifiedCore {
    /// The disqualification reason for this plan. It is the same text its
    /// branch is marked with. Computed from `lostConcepts`, never stored, and
    /// not a Codable key.
    public var reason: String {
        MigrationOrchestration.disqualificationReason(lostConcepts: lostConcepts)
    }
}
