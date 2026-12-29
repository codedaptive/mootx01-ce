// EstateCreateArguments.swift
//
// The arguments of `moot_community_estate_create` for
// `POST /api/lane/estate/create`.

/// `{"name"}`: the new estate's name, as the request sent it.
struct EstateCreateArguments: Encodable, Sendable {
    let name: String
}
