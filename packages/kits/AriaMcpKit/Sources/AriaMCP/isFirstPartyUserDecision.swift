import AriaMCPWire
import ServingLib

/// True when a first-party call would settle a decision only the user may make
/// (`AriaV2MemoryUserOnlyGate`): `moot_review_tunnel`, `moot_confirm_memory`,
/// or `moot_update_memory` with `mutation` exactly `accept` or `confirm`.
/// `FirstPartyProviderExecutor` refuses these under a restrictive recall
/// policy, the calls on which `reviewContext` attaches no `AriaV2TrustedUser`,
/// up front, before the gate would refuse them further down. It reads
/// the arguments before 1.1 normalization, which does not rename `mutation`.
func isFirstPartyUserDecision(name: String, arguments: [String: JSONValue]) -> Bool {
    switch name {
    case "moot_review_tunnel", "moot_confirm_memory":
        return true
    case "moot_update_memory":
        return ["accept", "confirm"].contains(arguments["mutation"]?.stringValue)
    default:
        return false
    }
}
