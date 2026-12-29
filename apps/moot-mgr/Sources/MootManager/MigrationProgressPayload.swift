// MigrationProgressPayload.swift
//
// A running migration's progress (`MigrationProgress` in the Community
// contract). The daemon's `operationID` is read; `operationId` is written, as
// the page's other ids are. Every other key is dropped.

/// The operation's id (what `POST /api/lane/estate/cancel` sends), its plan, and
/// the units done out of the total, as the daemon reports them.
struct MigrationProgressPayload: Codable, Equatable, Sendable {
    let operationId: String
    let plan: MigrationPlanPayload
    let completedUnits: Int
    let totalUnits: Int

    private enum WireKeys: String, CodingKey {
        case operationID, plan, completedUnits, totalUnits
    }

    /// Fails unless every field is present with its type and both unit counts
    /// are non-negative integers.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        operationId = try container.decode(String.self, forKey: .operationID)
        plan = try container.decode(MigrationPlanPayload.self, forKey: .plan)
        completedUnits = try container.decode(Int.self, forKey: .completedUnits)
        totalUnits = try container.decode(Int.self, forKey: .totalUnits)
        guard completedUnits >= 0, totalUnits >= 0 else {
            throw DecodingError.dataCorruptedError(forKey: .completedUnits, in: container,
                                                   debugDescription: "unit counts are non-negative")
        }
    }
}
