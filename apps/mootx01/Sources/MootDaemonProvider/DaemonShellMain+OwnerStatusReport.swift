import Foundation

extension DaemonShellMain {

    /// Encode the owner-status JSON report.
    ///
    /// Only the fields relevant to the `outcome` are included.  Absent optional
    /// fields are omitted entirely rather than carried as null — the probe's
    /// decoder uses explicit key-presence checks, so omitted fields are treated
    /// as "not provided" cleanly.
    static func ownerStatusReport(
        outcome: String,
        kind: ProviderKind? = nil,
        preferredKind: ProviderKind? = nil,
        verdict: String? = nil
    ) -> (code: Int32, output: String) {
        var object: [String: Any] = ["mode": "owner-status", "outcome": outcome]
        if let kind { object["kind"] = kind.rawValue }
        if let preferredKind { object["preferredKind"] = preferredKind.rawValue }
        if let verdict { object["verdict"] = verdict }
        guard let data = try? JSONSerialization.data(
            withJSONObject: object,
            options: [.sortedKeys, .withoutEscapingSlashes]
        ) else {
            return (ExitCode.failure.rawValue, #"{"mode":"owner-status","outcome":"report-encoding-failed"}"#)
        }
        return (ExitCode.success.rawValue, String(decoding: data, as: UTF8.self))
    }
}
