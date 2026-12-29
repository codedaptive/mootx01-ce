// ReviewSessionIDArguments.swift
//
// The arguments of `moot_community_review_complete` for
// `POST /api/lane/review/complete`.

/// `{"sessionID"}`: the lowercased id of a session the latest read offered.
struct ReviewSessionIDArguments: Encodable, Sendable {
    let sessionID: String
}
