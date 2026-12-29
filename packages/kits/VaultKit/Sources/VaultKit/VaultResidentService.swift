import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import GeniusLocusKit

// Continuous bidirectional sync between a MOOT estate and an Obsidian vault.
// The directions, conflict policy, deletions and startup resync are described in the VaultResidentService+*.swift files that implement them.

/// Resident mode service: continuous bidirectional vault ↔ estate sync.
///
/// Runs only when a caller constructs one and calls `start()`.
/// Resident cycles are serialized across actor suspension points, including the
/// watcher poll that consumes each delta. All mutation occurs on this actor;
/// callers may read `pendingConflicts`, `blockedDeletions` and `blockedImports`
/// from any context.
public actor VaultResidentService {

    static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit.ResidentService")

    // MARK: - Configuration

    let kit: GeniusLocusKit
    let handle: EstateHandle
    let vaultURL: URL
    let files: any ResidentVaultFiles
    let watcher: VaultWatcher

    /// How often to poll the estate for new exportable drawers (seconds).
    /// Set by the caller (default 60).
    let estatePollSeconds: Int

    /// Injected clock (determinism rule); the instant of every record, import and
    /// receipt the service writes.
    let now: @Sendable () -> Date

    // MARK: - State

    /// Conflict events detected by this service, in detection order. The estate
    /// remains authoritative; only an exportable estate version is written back,
    /// through the export privacy fence. Never auto-cleared.
    public internal(set) var pendingConflicts: [ResidentConflict] = []

    /// Vault deletions that were blocked (not applied to the estate).
    public internal(set) var blockedDeletions: [BlockedVaultDeletion] = []

    /// The operator's list of vault imports to look at, in detection order: inbound
    /// screen rejections and notes imported without a usable stamp (S-545). Only a
    /// screen rejection holds export to its path. One record per event, path and
    /// time only, never the note text; never cleared automatically, including when
    /// a hold ends or this instance restarts.
    public internal(set) var blockedImports: [BlockedVaultImport] = []

    /// Standing holds keyed by vault-relative path, retaining only the SHA-256
    /// digest of each rejected file's exact text. A nil digest holds a path whose
    /// first rejected-file read fails. Read failures never replace a known digest.
    /// Startup's whole-vault screen refreshes these without duplicating records.
    var blockedImportDigests: [String: SHA256.Digest?] = [:]

    /// Last agreed estate body and vault file, held only for this service run.
    /// The vault text is the text an export rendered, or the file text whose
    /// parse was imported.
    struct SyncedNote: Sendable, Equatable {
        let estateContent: String
        let vaultPath: String
        let vaultText: String
    }

    /// Nil paths mean the failed import covered the whole vault. The generation
    /// prevents an older in-flight success from clearing a newer failure.
    struct FailedImport: Sendable {
        let paths: Set<String>?
        let generation: UInt64
        /// Whether the failed attempt required startup row classification, which retries retain.
        let classifyStartupNotes: Bool
    }

    var syncedNotes: [UUID: SyncedNote] = [:]
    /// The text last read or written at each vault path, and the paths an export
    /// skipped because their file changed after that read.
    var readTexts = ResidentReadTexts()
    /// Vault text at a previously synced path an export moved the lineage away
    /// from, so the same old-file text does not record its stale-path conflict again.
    var stalePathTexts: [String: String] = [:]
    /// Each `pollVault` drain's own report (manual check, timed tick or export drain), keyed by its poll token.
    var pollReports: [UInt64: ReconcileReport] = [:]
    var lastImportFailure: FailedImport?
    /// Monotonic source of failed-import generations, poll tokens and run tokens.
    var generation: UInt64 = 0
    var estateExportTask: Task<Void, Never>?
    var running = false
    var runToken: UInt64 = 0
    var cycleActive = false
    var cycleWaiters: [CheckedContinuation<Bool, Never>] = []

    var importHook: (@Sendable (ImportStage) async -> Void)?

    // MARK: - Init

    /// - Parameters:
    ///   - kit: Opened GeniusLocusKit instance.
    ///   - handle: Estate to sync with the vault.
    ///   - vaultURL: Obsidian vault root directory.
    ///   - pollIntervalSeconds: VaultWatcher poll interval (default 10 s); at
    ///     least 1 second, or `start()` throws.
    ///   - estatePollSeconds: Estate→vault push interval (default 60 s); at
    ///     least 1 second, or `start()` throws.
    ///   - now: the clock, injected at the boundary (determinism). It gives the
    ///     instant of every record, import and receipt the service writes.
    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        vaultURL: URL,
        pollIntervalSeconds: Int = 10,
        estatePollSeconds: Int = 60,
        now: @escaping @Sendable () -> Date
    ) {
        self.init(
            kit: kit, handle: handle, files: DiskResidentVaultFiles(vaultURL: vaultURL),
            pollIntervalSeconds: pollIntervalSeconds, estatePollSeconds: estatePollSeconds,
            now: now
        )
    }

    /// A service whose every vault read and write, its watcher's included, goes
    /// through `files`; `files.vaultURL` names the vault.
    init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        files: any ResidentVaultFiles,
        pollIntervalSeconds: Int = 10,
        estatePollSeconds: Int = 60,
        now: @escaping @Sendable () -> Date
    ) {
        self.kit = kit
        self.handle = handle
        self.files = files
        self.vaultURL = files.vaultURL
        self.watcher = VaultWatcher(files: files, pollIntervalSeconds: pollIntervalSeconds)
        self.estatePollSeconds = estatePollSeconds
        self.now = now
    }
}
