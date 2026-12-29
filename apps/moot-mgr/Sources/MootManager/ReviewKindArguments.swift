// ReviewKindArguments.swift
//
// The arguments of `moot_community_review_session` for
// `GET /api/lane/review/session?kind=`, and the review kinds the Community
// contract names.

/// `{"kind"}`: the review kind the session is asked for.
struct ReviewKindArguments: Encodable, Sendable {
    /// The Community contract's review kinds: the only values a session request,
    /// a dashboard mode or a session may carry.
    static let kinds: Set<String> = ["morning", "endOfDay", "weekly"]

    let kind: String
}
