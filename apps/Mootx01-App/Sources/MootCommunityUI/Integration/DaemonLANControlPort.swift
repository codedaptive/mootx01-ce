import Foundation
import MootCommunityGateway
import ServingLib

public actor DaemonLANControlPort: LANControlPort {
    private let callerBox: CommunityFeatureCallerBox

    public init(callerBox: CommunityFeatureCallerBox) {
        self.callerBox = callerBox
    }

    public func loadServingStatus() async -> LANServingStatus {
        guard let object = await callerBox.call("moot_community_lan_status")?.objectValue else {
            return .blocked(reason: "daemon-unavailable-or-malformed")
        }
        return Self.status(object) ?? .blocked(reason: "malformed-daemon-response")
    }

    public func loadServingPolicy() async -> LANServingPolicyLoadOutcome {
        guard let response = await callerBox.call("moot_community_lan_policy") else {
            return .blocked(reason: "daemon-unavailable")
        }
        guard let object = response.objectValue,
              let eligible = int(object["eligibleCount"]), eligible >= 0,
              let ineligible = int(object["ineligibleCount"]), ineligible >= 0,
              let description = object["policyDescription"]?.stringValue else {
            return .failed(reason: "malformed-daemon-response")
        }
        return .loaded(LANServingPolicy(
            eligibleCount: eligible,
            ineligibleCount: ineligible,
            policyDescription: description
        ))
    }

    public func startServing() async -> LANStartOutcome {
        guard let object = await callerBox.call("moot_community_lan_start")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        switch object["outcome"]?.stringValue {
        case "started":
            guard let endpoint = object["endpoint"]?.stringValue,
                  let auth = Self.authentication(object["authentication"]?.stringValue) else {
                return .failed(reason: "malformed-daemon-response")
            }
            return .started(endpoint: endpoint, authState: auth)
        case "denied": return .denied(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    public func stopServing() async -> LANStopOutcome {
        guard let object = await callerBox.call("moot_community_lan_stop")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        guard object["outcome"]?.stringValue == "stopped" else {
            return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
        return .stopped
    }

    public func refreshEligibility() async -> LANEligibilityUpdateOutcome {
        guard let object = await callerBox.call("moot_community_lan_refresh_eligibility")?.objectValue else {
            return .failed(reason: "daemon-unavailable-or-malformed")
        }
        switch object["outcome"]?.stringValue {
        case "updated":
            guard let eligible = int(object["eligibleCount"]),
                  let ineligible = int(object["ineligibleCount"]) else {
                return .failed(reason: "malformed-daemon-response")
            }
            return .updated(newEligibleCount: eligible, newIneligibleCount: ineligible)
        case "refused": return .refused(reason: object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(reason: object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }

    private static func status(_ object: [String: JSONValue]) -> LANServingStatus? {
        switch object["state"]?.stringValue {
        case "stopped": return .stopped
        case "starting": return .starting
        case "active":
            guard let endpoint = object["endpoint"]?.stringValue,
                  let auth = authentication(object["authentication"]?.stringValue) else { return nil }
            return .active(endpoint: endpoint, authState: auth)
        case "interrupted":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .interrupted(reason: reason)
        case "blocked":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .blocked(reason: reason)
        case "failed":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .failed(reason: reason)
        default: return nil
        }
    }

    private static func authentication(_ raw: String?) -> LANAuthenticationState? {
        switch raw {
        case "valid": return .valid
        case "expired": return .expired
        case "notObtained": return .notObtained
        default: return nil
        }
    }
}
