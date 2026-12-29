// ManagerLaneKnownCodes.swift
//
// The fixed list of lane error codes moot-mgr reports as sent. Whatever answers
// on the lane port chooses the code in a refusal it sends; a code outside this
// list is reported as `refused`, so no other text reaches a reply.

/// moot-mgr's own lane error codes and the daemon's refusal codes (§5.6).
enum ManagerLaneKnownCodes {
    private static let codes: Set<String> = [
        "lane_not_running", "lane_unreachable", "password_too_short", "password_not_set",
        "unauthorized", "setup_refused", "throttled", "busy", "unavailable", "bad_response",
        "weak_verifier", "daemon_not_verified", "credential_stale", "refused", "bad_request",
        "exchange_invalid", "token_required", "token_invalid", "bad_verifier", "not_in_scope",
        "forbidden_origin", "misdirected_request", "payload_too_large", "not_found",
        "method_not_allowed",
    ]

    /// `code` when it is in the list; `refused` otherwise.
    static func filter(_ code: String) -> String {
        codes.contains(code) ? code : "refused"
    }
}
