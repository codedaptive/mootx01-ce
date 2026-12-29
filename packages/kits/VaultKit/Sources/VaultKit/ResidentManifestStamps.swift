import Foundation
import MootProductIdentity
import OSLog

/// The export-manifest stamps one resident cycle has earned (S-36), and the
/// manifest reads and writes around them.
///
/// A cycle stamps a path when it sets that path's baseline, and commits its
/// stamps once, after its baselines are set. An export whose vault write throws
/// stamps only the notes whose files read back as exactly their rendered text.
/// Before a cycle writes a path (an export's vault write or
/// an import's estate write) it pre-clears that path's row id, so a crash inside
/// the cycle leaves the path with no usable stamp once the pre-clear is written.
/// Manifest failures are logged, never thrown: a vault the manifest cannot be
/// written in still syncs, and its paths keep any stamp the manifest already
/// holds, or read as stampless on the next restart when it holds none.
struct ResidentManifestStamps {

    private static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit.ResidentService")

    /// Stamps keyed by vault-relative path; a later stamp of a path replaces an earlier one.
    private(set) var entries: [String: VaultExportManifestEntry] = [:]

    /// Stamp `path` with the SHA-256 of `vaultText` and the row the baseline's estate body came from.
    mutating func stamp(path: String, vaultText: String, drawerID: String?) {
        entries[path] = VaultExportManifestEntry(
            sha256: VaultExportManifestEntry.sha256Hex(of: vaultText), drawerID: drawerID
        )
    }

    /// Merge this cycle's stamps into the vault's manifest; nothing is written when there are none.
    func commit(to files: any ResidentVaultFiles, stampedAt: Date) {
        Self.merge(entries, into: files, stampedAt: stampedAt, purpose: "stamp")
    }

    /// Clear the row id of each path in `texts` (path to the text about to be
    /// written or imported) before a cycle writes it. A path keeps its current
    /// manifest hash when it has one, else takes the hash of its text.
    /// An unreadable manifest is read as holding no entries, and its one
    /// `.preclearRead` line goes to `log`, which forwards to the service logger
    /// unless a caller passes its own sink.
    static func preclear(
        _ texts: [String: String], in files: any ResidentVaultFiles, stampedAt: Date,
        log: (String) -> Void = { ResidentManifestStamps.log.error("\($0, privacy: .public)") }
    ) {
        guard !texts.isEmpty else { return }
        let current: [String: VaultExportManifestEntry]
        do {
            current = try files.readManifest()?.files ?? [:]
        } catch {
            log(logLine(.preclearRead, error: error))
            current = [:]
        }
        let cleared = texts.reduce(into: [String: VaultExportManifestEntry]()) { result, item in
            result[item.key] = VaultExportManifestEntry(
                sha256: current[item.key]?.sha256 ?? VaultExportManifestEntry.sha256Hex(of: item.value),
                drawerID: nil
            )
        }
        merge(cleared, into: files, stampedAt: stampedAt, purpose: "pre-clear")
    }

    /// The vault's manifest for the startup restart decision; `nil`, so that
    /// every path is stampless, when there is none or it cannot be read.
    static func readForRestart(from files: any ResidentVaultFiles) -> VaultExportManifest? {
        do {
            return try files.readManifest()
        } catch {
            log.error("\(logLine(.restartRead, error: error), privacy: .public)")
            return nil
        }
    }

    private static func merge(
        _ stamps: [String: VaultExportManifestEntry], into files: any ResidentVaultFiles,
        stampedAt: Date, purpose: String
    ) {
        guard !stamps.isEmpty else { return }
        do {
            try files.mergeManifest(stamps, stampedAt: stampedAt)
        } catch {
            log.error("\(logLine(.merge(purpose: purpose), error: error), privacy: .public)")
        }
    }

    /// The manifest step a failure log line names.
    enum LoggedStep: Equatable {
        case preclearRead, restartRead
        /// A merge, named by its purpose (`stamp` or `pre-clear`).
        case merge(purpose: String)
    }

    /// The one line logged when `step` fails with `error`.
    static func logLine(_ step: LoggedStep, error: any Error) -> String {
        switch step {
        case .preclearRead:
            "VaultResidentService: export manifest unreadable; pre-clear keeps the text hashes: \(error)"
        case .restartRead:
            "VaultResidentService: export manifest unreadable; restart treats every path as stampless: \(error)"
        case .merge(let purpose):
            "VaultResidentService: export manifest \(purpose) failed: \(error)"
        }
    }
}
