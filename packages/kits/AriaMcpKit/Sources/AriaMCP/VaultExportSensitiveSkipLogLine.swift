// VaultExportSensitiveSkipLogLine.swift

import OSLog

/// The notice vault export logs when it skips a sensitive dataset handle's
/// CSV, split into the parts the unified log marks private or public.
struct VaultExportSensitiveSkipLogLine: Equatable, Sendable {
    /// The handle note's vault-relative path. Private because a path can name
    /// the dataset or its owner.
    let privatePath: String
    /// The note's sensitivity label. Public: the vault export gate passes it only for a restricted or secret tier name (any letter case), never a path.
    let publicSensitivity: String

    /// A note with no `sensitivity` frontmatter is labelled "restricted".
    init(notePath: String, frontmatterSensitivity: String?) {
        privatePath = notePath
        publicSensitivity = frontmatterSensitivity ?? "restricted"
    }

    /// Writes the notice to the unified log, which shows the path as
    /// `<private>` unless private-data logging is enabled.
    func writeToUnifiedLog() {
        Logging.osLog.notice(
            "vault_export: sensitive dataset handle at \(privatePath, privacy: .private) (sensitivity: \(publicSensitivity, privacy: .public)) — note exported, CSV skipped per MX-TAB-SEC-1 A4")
    }
}
