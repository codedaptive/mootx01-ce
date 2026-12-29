// ObsidianReasonCodes.swift
//
// The reason codes an Obsidian sync status or outcome may carry to the page. A
// reason comes from the daemon, so one outside this list is answered as
// `unknown` and never shown as the daemon wrote it.

/// The Obsidian sync reason codes moot-mgr passes through.
enum ObsidianReasonCodes {
    private static let known: Set<String> = [
        "vault-authorization-missing", "vault-access-revoked", "sync-not-retryable", "unexpected-failure",
        "daemon-blocked",
    ]

    /// `code` when it is one of the known codes; `unknown` otherwise.
    static func filter(_ code: String) -> String {
        known.contains(code) ? code : "unknown"
    }
}
