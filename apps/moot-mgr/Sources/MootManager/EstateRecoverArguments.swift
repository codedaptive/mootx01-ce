// EstateRecoverArguments.swift
//
// The arguments of `moot_community_estate_recover` for
// `POST /api/lane/estate/recover`.

/// `{"choiceID"}`: a recovery choice id from the daemon's latest offer.
struct EstateRecoverArguments: Encodable, Sendable {
    let choiceID: String
}
