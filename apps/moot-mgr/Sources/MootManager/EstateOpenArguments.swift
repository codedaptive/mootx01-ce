// EstateOpenArguments.swift
//
// The arguments of `moot_community_estate_open` for
// `POST /api/lane/estate/open`.

/// `{"estateID"}`: the estate's UUID, lowercased.
struct EstateOpenArguments: Encodable, Sendable {
    let estateID: String
}
