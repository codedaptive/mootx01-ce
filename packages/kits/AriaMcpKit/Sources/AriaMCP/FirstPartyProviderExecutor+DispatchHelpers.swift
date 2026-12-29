// FirstPartyProviderExecutor+DispatchHelpers.swift
import AriaMCPWire
import Foundation
import ServingLib

extension FirstPartyProviderExecutor {
    func restrictive(_ policy: FirstPartyRecallPolicy) -> Bool {
        policy.maximumSensitivity != .elevated || policy.exportability != .any
    }

    /// The native app's established names are the 1.1 caller grammar. The
    /// lower v2 services retain their typed internal names, so translation is
    /// performed once at this authenticated provider boundary.
    func normalizeMutationArguments(
        name: String,
        _ arguments: [String: JSONValue]
    ) -> [String: JSONValue] {
        var normalized = arguments
        func rename(_ source: String, _ destination: String) {
            if let value = normalized.removeValue(forKey: source) {
                normalized[destination] = value
            }
        }
        switch name {
        case "moot_update_memory", "moot_withdraw_memory", "moot_confirm_memory":
            rename("id", "memory_id")
        case "moot_erase_memory":
            rename("id", "memory_id")
            rename("confirmed", "confirmation")
        case "moot_move_memory":
            rename("id", "memory_id")
            rename("location", "room")
        case "moot_review_tunnel":
            rename("verdict", "decision")
        case "moot_retire_fact":
            rename("id", "fact_id")
        default:
            break
        }
        return normalized
    }

    func listAuthorization(estateID: UUID, callerID: String, policy: FirstPartyRecallPolicy) -> AriaV2MemoryListAuthorizationState {
        let policyVersion = "first-party-v1:\(policy.maximumSensitivity):\(policy.exportability)"
        return .init(estateID: estateID, callerID: callerID, contextID: "first-party-provider",
                     policyVersion: policyVersion, generation: "\(estateID.uuidString.lowercased()):\(callerID):\(policyVersion)")
    }

    func refusal(_ tool: String, code: String, message: String) -> JSONValue {
        AriaV2Envelope.refusal(tool: tool, error: .init(code: code, message: message, retryable: false))
    }
}
