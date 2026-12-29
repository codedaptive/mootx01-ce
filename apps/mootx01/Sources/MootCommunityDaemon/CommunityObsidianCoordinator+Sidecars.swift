// CommunityObsidianCoordinator+Sidecars.swift
// The Obsidian sidecar files, written atomically, and the ISO8601 reader for their dates.
// SIDECAR: obsidian-authorization.json
// ───────────────────────────────────────────────────────────────────────────
// { "estateID": "<uuid>", "vaultURL": "file:///...", "displayName": "...", "bookmarkData": "<base64>",
//   "needsRenewal": false, "renewalReason": null }
//
// SIDECAR: obsidian-state.json
// ───────────────────────────────────────────────────────────────────────────
// { "enabled": false, "checkpointAt": null, "recordCount": null,
//   "interruptedReason": null, "interruptedRetryable": null }
//
// Both sidecars are written atomically (write .tmp then rename) so a crash
// mid-write never corrupts them.

import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    // MARK: - Sidecar: obsidian-authorization.json

    /// Read authorization from disk. Returns nil if file absent or unparseable.
    func readAuthorization() -> PersistedAuthorization? {
        guard let data = try? Data(contentsOf: authorizationURL) else { return nil }
        return try? JSONDecoder().decode(PersistedAuthorization.self, from: data)
    }

    /// Write authorization atomically (.tmp then rename).
    func writeAuthorization(_ auth: PersistedAuthorization) {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .prettyPrinted]
        guard let data = try? encoder.encode(auth) else {
            log.error("obsidian: authorization encode failed")
            return
        }
        atomicWrite(data: data, to: authorizationURL)
    }

    // MARK: - Sidecar: obsidian-state.json

    /// Read state from disk. Returns a default (disabled, no checkpoint) if absent/unparseable.
    func readState() -> PersistedSyncState {
        guard let data = try? Data(contentsOf: stateURL) else {
            return PersistedSyncState(
                enabled: false,
                checkpointAt: nil,
                recordCount: nil,
                interruptedReason: nil,
                interruptedRetryable: nil
            )
        }
        return (try? JSONDecoder().decode(PersistedSyncState.self, from: data))
            ?? PersistedSyncState(
                enabled: false,
                checkpointAt: nil,
                recordCount: nil,
                interruptedReason: nil,
                interruptedRetryable: nil
            )
    }

    /// Write state atomically (.tmp then rename).
    func writeState(_ state: PersistedSyncState) {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .prettyPrinted]
        guard let data = try? encoder.encode(state) else {
            log.error("obsidian: state encode failed")
            return
        }
        atomicWrite(data: data, to: stateURL)
    }

    // MARK: - Atomic write helper

    /// Write data atomically by writing to a .tmp file then renaming.
    ///
    /// A crash mid-write never corrupts the target file — the rename is
    /// atomic at the kernel level on APFS/HFS+.
    private func atomicWrite(data: Data, to url: URL) {
        let tmp = url.appendingPathExtension("tmp")
        do {
            try data.write(to: tmp, options: .atomic)
            _ = try FileManager.default.replaceItemAt(url, withItemAt: tmp)
        } catch {
            // Fallback: write directly (less safe but preserves the intent).
            do {
                try data.write(to: url, options: .atomic)
                try? FileManager.default.removeItem(at: tmp)
            } catch {
                log.error("obsidian: atomic write failed to \(url.lastPathComponent, privacy: .public): \(error, privacy: .public)")
            }
        }
    }

    // MARK: - Date helpers

    /// Parse an ISO8601 date string back to a Date. Returns nil on failure.
    func parseISO8601(_ str: String?) -> Date? {
        guard let str else { return nil }
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = fmt.date(from: str) { return d }
        let fmt2 = ISO8601DateFormatter()
        fmt2.formatOptions = [.withInternetDateTime]
        return fmt2.date(from: str)
    }
}
