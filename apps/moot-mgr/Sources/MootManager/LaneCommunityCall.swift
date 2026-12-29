// LaneCommunityCall.swift
//
// The `params` of a `tools/call` for a Community contract tool sent on the
// manager lane (HTTPReadAPI+LaneCommunityRoute.swift). Community tools use
// their own grammar and carry no provider tuple (MOOTX01_APP_INTERFACE §2).

/// `{"name", "arguments"}`: one Community tool and its fixed-shape arguments.
struct LaneCommunityCall<Arguments: Encodable & Sendable>: Encodable, Sendable {
    let name: String
    let arguments: Arguments
}
