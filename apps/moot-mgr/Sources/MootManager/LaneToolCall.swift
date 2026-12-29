// LaneToolCall.swift
//
// The `params` of a `tools/call` sent on the manager lane by the gated feature
// routes (HTTPReadAPI+LaneToolRoute.swift).

/// `{"name", "arguments", "first_party_provider"}`: one first-party tool, its
/// fixed-shape arguments, and the provider tuple moot-mgr is built against.
struct LaneToolCall<Arguments: Encodable & Sendable>: Encodable, Sendable {
    let name: String
    let arguments: Arguments
    let firstPartyProvider = FirstPartyProviderTuple.current

    enum CodingKeys: String, CodingKey {
        case name, arguments
        case firstPartyProvider = "first_party_provider"
    }

    init(name: String, arguments: Arguments) {
        self.name = name
        self.arguments = arguments
    }
}
