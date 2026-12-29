// QueueKit+Maildir.swift
//
// Maildir setup and the stale tmp/ sweep, with its age threshold.

import Foundation

/// Stale `tmp/` files older than this on init are deleted per SPEC
/// B-7. A file stranded in `tmp/` indicates a crash between write and
/// rename; it was never visible in `new/` so removal is safe.
public let staleTmpThreshold: TimeInterval = 5 * 60  // 5 minutes

extension QueueKit {
    // MARK: - Maildir directory management (SPEC I-2, B-7)

    // claim/ holds in-progress two-step claims (new/ → claim/<32hex>-name →
    // cur/name); see FilesystemBackend.claimEntry and QUEUEKIT_SPEC I-3.
    public static let maildirSubdirs = ["tmp", "new", "cur", "claim", "done"]

    public static func ensureMaildir(root: URL) throws {
        let fm = FileManager.default
        for sub in maildirSubdirs {
            let dir = root.appendingPathComponent(sub)
            if !fm.fileExists(atPath: dir.path) {
                do {
                    try fm.createDirectory(
                        at: dir,
                        withIntermediateDirectories: true)
                } catch {
                    throw QueueError.directoryCreationFailed(
                        path: dir.path, underlying: error)
                }
            }
        }
    }

    public static func cleanStaleTmpFiles(root: URL) throws {
        let fm = FileManager.default
        let tmp = root.appendingPathComponent("tmp")
        if !fm.fileExists(atPath: tmp.path) { return }
        // SPEC I-8: sanctioned infrastructure clock read (tmp/ stale sweep).
        let now = Date()
        let entries = try fm.contentsOfDirectory(
            atPath: tmp.path)
        for entry in entries {
            let path = tmp.appendingPathComponent(entry).path
            let attrs = try? fm.attributesOfItem(atPath: path)
            if let mtime = attrs?[.modificationDate] as? Date {
                if now.timeIntervalSince(mtime) > staleTmpThreshold {
                    try? fm.removeItem(atPath: path)
                }
            }
        }
    }
}
