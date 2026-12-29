// ReviewActionArguments.swift
//
// The arguments of `moot_community_review_apply` and
// `moot_community_review_reverse` for `POST /api/lane/review/apply` and
// `/reverse`.

/// `{"actionID","sessionID"}`: a lowercased action id the session offered, and
/// that session's lowercased id.
struct ReviewActionArguments: Encodable, Sendable {
    let actionID: String
    let sessionID: String
}
