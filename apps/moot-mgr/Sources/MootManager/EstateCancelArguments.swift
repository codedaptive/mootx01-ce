// EstateCancelArguments.swift
//
// The arguments of `moot_community_estate_cancel` for
// `POST /api/lane/estate/cancel`.

/// `{"operationID"}`: the running operation's UUID, lowercased.
struct EstateCancelArguments: Encodable, Sendable {
    let operationID: String
}
