// EstateReasonCodes.swift
//
// The reason codes an estate lifecycle state may carry to the page. A reason
// comes from the daemon, so one outside the Community contract's list is
// answered as `unknown` and never shown as the daemon wrote it.

/// The Community contract's estate lifecycle reason codes.
enum EstateReasonCodes {
    private static let known: Set<String> = [
        "action-refused", "authority-insufficient", "daemon-blocked", "estate-corrupt", "estate-incompatible",
        "estate-key-missing", "estate-missing", "format-unsupported", "migration-interrupted", "migration-required",
        "operation-cancelled", "posture-mismatch", "unexpected-failure",
    ]

    /// `code` when it is one of the known codes; `unknown` otherwise.
    static func filter(_ code: String) -> String {
        known.contains(code) ? code : "unknown"
    }
}
