// LanReasonCodes.swift
//
// The reason codes a LAN status or outcome may carry to the page. A reason
// comes from the daemon, so one outside this list is answered as `unknown` and
// never shown as the daemon wrote it. `encode-failed` is the daemon's LAN
// fetch error body, not a community-1.1 reason code, so it is not admitted.

/// The LAN reason codes moot-mgr passes through.
enum LanReasonCodes {
    private static let known: Set<String> = [
        "lan-authority-missing", "lan-policy-forbidden", "lan-network-unavailable", "lan-credential-expired",
        "unexpected-failure", "daemon-blocked",
    ]

    /// `code` when it is one of the known codes; `unknown` otherwise.
    static func filter(_ code: String) -> String {
        known.contains(code) ? code : "unknown"
    }
}
