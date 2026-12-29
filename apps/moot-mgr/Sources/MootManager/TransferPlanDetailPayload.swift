// TransferPlanDetailPayload.swift
//
// A transfer plan (`TransferPlan` in the Community contract), the `plan` of an
// import or export plan answer: the format, counts, whether it may run, and
// the token an execute route takes. The format is flattened to its filtered
// name and `recognized`; every other key is dropped (MOOT_MGR_SPEC §17.2).

/// One plan: format, counts (each at least zero), permission and token.
struct TransferPlanDetailPayload: Codable, Equatable, Sendable {
    let format: String
    let recognized: Bool
    let candidateCount: Int
    let conflictCount: Int
    let invalidCount: Int
    let policyExclusionCount: Int
    let estimatedTransferCount: Int
    let executionPermitted: Bool
    let planToken: String

    private enum CodingKeys: String, CodingKey {
        case format, recognized, candidateCount, conflictCount, invalidCount, policyExclusionCount,
             estimatedTransferCount, executionPermitted, planToken
    }

    /// Fails unless every field reads with its type, every count is at least
    /// zero and the plan token is not empty.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let format = try container.decode(TransferFormatReply.self, forKey: .format)
        self.format = format.name
        recognized = format.recognized
        candidateCount = try container.decode(Int.self, forKey: .candidateCount)
        conflictCount = try container.decode(Int.self, forKey: .conflictCount)
        invalidCount = try container.decode(Int.self, forKey: .invalidCount)
        policyExclusionCount = try container.decode(Int.self, forKey: .policyExclusionCount)
        estimatedTransferCount = try container.decode(Int.self, forKey: .estimatedTransferCount)
        executionPermitted = try container.decode(Bool.self, forKey: .executionPermitted)
        planToken = try container.decode(String.self, forKey: .planToken)
        let counts = [candidateCount, conflictCount, invalidCount, policyExclusionCount, estimatedTransferCount]
        guard counts.allSatisfy({ $0 >= 0 }), !planToken.isEmpty else {
            throw DecodingError.dataCorruptedError(forKey: .planToken, in: container, debugDescription: "bad plan")
        }
    }
}
