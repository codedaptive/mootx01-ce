// TransferReasonCodes.swift
//
// The reason codes a transfer outcome or job state may carry to the page. A
// reason comes from the daemon, so one outside this list is answered as
// `unknown` and never shown as the daemon wrote it. The daemon denies a bad
// export file name with `input-malformed` or `destination-forbidden` (transfer
// contract 1.3.0). The known set is `plan-stale`, `policy-refused`,
// `permission-revoked`, `unexpected-failure`, `daemon-blocked`,
// `job-interrupted` and `destination-exists`, the code for an export whose
// destination already exists. `input-malformed` and `destination-forbidden` are
// not in that set, so they reach the page as `unknown`.

/// The transfer reason codes moot-mgr passes through.
enum TransferReasonCodes {
    private static let known: Set<String> = [
        "plan-stale", "policy-refused", "permission-revoked", "unexpected-failure", "daemon-blocked", "job-interrupted",
        "destination-exists",
    ]

    /// `code` when it is one of the known codes; `unknown` otherwise.
    static func filter(_ code: String) -> String {
        known.contains(code) ? code : "unknown"
    }
}
