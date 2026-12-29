// ReviewDuplicateArguments.swift
//
// The arguments of `moot_community_review_resolve_duplicate` for
// `POST /api/lane/review/resolve-duplicate`.

/// `{"groupID","choiceID","sessionID"}`: a lowercased duplicate group id, a
/// choice the session offered in that group, and that session's id.
struct ReviewDuplicateArguments: Encodable, Sendable {
    let groupID: String
    let choiceID: String
    let sessionID: String
}
