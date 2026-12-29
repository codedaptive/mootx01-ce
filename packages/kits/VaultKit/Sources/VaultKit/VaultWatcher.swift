import Foundation
import MootProductIdentity
import OSLog

// VaultWatcher.swift
//
// A lightweight directory watcher for the Obsidian vault. Uses a polling
// loop rather than the FSEvents C API so the implementation is cross-platform
// (macOS and Linux). The poll interval governs maximum detection latency;
// 10 seconds is the default (the caller passes the interval to `init`).
//
// "Debounce" is achieved by collecting all changed paths within each poll
// interval and delivering them in a single batch callback. Multiple rapid
// file events (e.g. Obsidian saving frontmatter then body) collapse into
// one reconcile call.
//
// The watcher tracks modification dates of every .md file in the vault
// directory tree, listed by its ResidentVaultFiles, and fires the callback when any date changes or a file
// appears/disappears. Hidden files and non-.md files are ignored.

/// A polling vault-directory watcher.
///
/// Call `start(onChange:)` to begin watching. The `onChange` closure
/// receives a set of vault-relative paths (e.g. `"Projects/Sprint.md"`)
/// for every file whose modification date changed since the last poll.
/// An empty set is never delivered.
///
/// Vault deletions (paths seen on an earlier poll and absent now) arrive in
/// the closure's second argument, `deletedPaths`. The service decides what
/// to do with them (report, do not erase).
public actor VaultWatcher {

    private static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit.Watcher")

    /// The vault root directory being watched.
    let vaultURL: URL

    /// Poll interval in seconds (default 10), as given to `init`.
    let pollIntervalSeconds: Int

    // Last-seen modification dates, keyed by vault-relative path.
    private var lastSeen: [String: Date] = [:]
    private var watchTask: Task<Void, Never>?
    // The handler passed to `start(onChange:)`. Held on the actor so the timer
    // loop and `checkNow()` deliver through the same path; nil while stopped.
    private var onChange: (@Sendable ([String], [String]) async -> Void)?
    // Where each poll reads the vault's .md modification dates.
    private let files: any ResidentVaultFiles

    public init(vaultURL: URL, pollIntervalSeconds: Int = 10) {
        self.init(files: DiskResidentVaultFiles(vaultURL: vaultURL), pollIntervalSeconds: pollIntervalSeconds)
    }

    init(files: any ResidentVaultFiles, pollIntervalSeconds: Int = 10) {
        self.vaultURL = files.vaultURL
        self.pollIntervalSeconds = pollIntervalSeconds
        self.files = files
    }

    // MARK: - Lifecycle

    /// Start polling. `onChange` is called on each poll that detects changes.
    ///
    /// Throws `VaultResidentError.invalidPollInterval` (setting "vault poll
    /// interval") when `pollIntervalSeconds` is below 1, before it reads the
    /// vault or starts the timer.
    ///
    /// - Parameters:
    ///   - onChange: Async closure receiving changed vault-relative paths and
    ///     deleted vault-relative paths detected in this poll cycle.
    public func start(onChange: @Sendable @escaping ([String], [String]) async -> Void) throws {
        try start(onChange: onChange, onTick: nil)
    }

    /// Start with an optional cycle-entry tick instead of polling directly.
    /// The resident's tick acquires its gate before calling `checkNow`, so no
    /// delta is consumed while another resident import or export is suspended.
    /// Refuses an interval below 1 second as `start(onChange:)` does.
    /// `baseline`, when given, is the snapshot the first poll compares
    /// against, so a change made after the caller took it is a delta on that
    /// poll; when nil, the watcher reads the vault now.
    func start(
        onChange: @Sendable @escaping ([String], [String]) async -> Void,
        onTick: (@Sendable () async -> Void)?,
        baseline: [String: Date]? = nil
    ) throws {
        guard pollIntervalSeconds >= 1 else {
            throw VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: pollIntervalSeconds)
        }
        guard watchTask == nil else { return }
        self.onChange = onChange
        // Seed the first snapshot (the caller's baseline, else the vault now)
        // without firing the callback.
        lastSeen = baseline ?? files.markdownModificationDates()
        let intervalNs = UInt64(pollIntervalSeconds) * 1_000_000_000
        watchTask = Task { [weak self] in
            while !Task.isCancelled {
                do { try await Task.sleep(nanoseconds: intervalNs) } catch { break }
                guard let self else { break }
                if let onTick {
                    await onTick()
                } else {
                    await self.checkNow()
                }
            }
        }
    }

    /// Stop polling and cancel the watch task.
    ///
    /// A delivery already in progress runs to completion; no poll starts after
    /// `stop()` returns.
    public func stop() {
        watchTask?.cancel()
        watchTask = nil
        onChange = nil
    }

    /// Run one poll cycle now and deliver any deltas to the `onChange` handler.
    ///
    /// The default timer calls this directly; a resident timer first enters the
    /// service's cycle gate, then calls this through its admitted poll core.
    /// Returns after the change handler, so callers can observe its effects
    /// without waiting for the cooperative thread pool to wake a timer task.
    /// No-op while the watcher is stopped.
    func checkNow() async {
        guard let onChange else { return }
        let (changed, deleted) = poll()
        guard !changed.isEmpty || !deleted.isEmpty else { return }
        Self.log.info("VaultWatcher: \(changed.count) changed, \(deleted.count) deleted in \(self.vaultURL.lastPathComponent, privacy: .public)")
        await onChange(changed, deleted)
    }

    // MARK: - Poll

    /// Compare the current snapshot to `lastSeen`, update state, return deltas.
    private func poll() -> ([String], [String]) {
        let current = files.markdownModificationDates()
        let (changed, deleted) = VaultSnapshotDelta.between(previous: lastSeen, current: current)
        lastSeen = current
        return (changed, deleted)
    }
}
