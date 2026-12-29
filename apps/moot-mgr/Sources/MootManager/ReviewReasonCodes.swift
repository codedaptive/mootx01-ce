// ReviewReasonCodes.swift
//
// The reason codes a review mode or outcome may carry to the page. A reason
// comes from the daemon, so one outside this list is answered as `unknown` and
// never shown as the daemon wrote it.
//
// `ever-accepted` and `above-unlock` are in the Community contract's reasonCodes
// (contract.json), so they are kept.

/// The review reason codes moot-mgr passes through.
enum ReviewReasonCodes {
    private static let known: Set<String> = [
        "action-conflict", "action-refused", "authority-insufficient", "daemon-blocked", "review-session-stale",
        "unexpected-failure", "ever-accepted", "above-unlock",
    ]

    /// `code` when it is one of the known codes; `unknown` otherwise.
    static func filter(_ code: String) -> String {
        known.contains(code) ? code : "unknown"
    }
}
