// TransferPlan+JSON.swift
// The contract JSON encoding of TransferPlan.

import Foundation
import AriaMCP
import ServingLib

extension TransferPlan {
    func toJSONValue() -> JSONValue {
        .object([
            "format": format.toJSONValue(),
            "candidateCount":        .integer(Int64(candidateCount)),
            "conflictCount":         .integer(Int64(conflictCount)),
            "invalidCount":          .integer(Int64(invalidCount)),
            "policyExclusionCount":  .integer(Int64(policyExclusionCount)),
            "estimatedTransferCount":.integer(Int64(estimatedTransferCount)),
            "executionPermitted":    .bool(executionPermitted),
            "planToken":             .string(planToken),
        ])
    }
}
