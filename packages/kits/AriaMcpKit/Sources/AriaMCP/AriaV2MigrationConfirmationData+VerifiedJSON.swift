// AriaV2MigrationConfirmationData+VerifiedJSON.swift — the verified confirmation receipt's wire object.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2MigrationConfirmationData {
    func verifiedJSON() throws -> JSONValue {
        let verified = discardOutcomes.compactMap { outcome -> UUID? in
            switch outcome.status { case .discarded, .alreadyDiscarded: return outcome.branchID; default: return nil }
        }
        guard Set(discardedBranchIDs) == Set(verified) else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "Migration cleanup receipt did not contain verified discarded branch ids.")
        }
        // A discard-only receipt has no promoted branch, so the status says
        // "discarded" and the promoted id key is absent rather than null.
        var object: [String: JSONValue] = [
            "status": .string(promotedBranchID == nil ? "discarded" : "promoted"),
            "discarded_branch_ids": .array(discardedBranchIDs.map { .string(AriaV2ArgumentDecoder.canonicalUUID($0)) }),
            "discard_outcomes": .array(discardOutcomes.map { .object([
                "branch_id": .string(AriaV2ArgumentDecoder.canonicalUUID($0.branchID)), "status": .string($0.status.rawValue),
            ]) }),
        ]
        if let promotedBranchID {
            object["promoted_branch_id"] = .string(AriaV2ArgumentDecoder.canonicalUUID(promotedBranchID))
        }
        return .object(object)
    }
}
