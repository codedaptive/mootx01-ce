// VaultTools+Hashing.swift
// Note hashing and vault path helpers.

import Foundation
import CryptoKit

extension VaultTools {

    // MARK: - Hashing

    /// Enumerate every `.md` note file under `vaultURL` and hash it: the
    /// lowercase hex SHA-256 of its raw bytes, keyed by vault-relative path.
    /// Mirrors `ObsidianAdapter.toIR` exactly:
    /// - `.skipsHiddenFiles` so `.moot/export-manifest.json` is never included
    ///   among the notes.
    /// - Skips non-regular `.md` entries (directories, symlinks, special files
    ///   with a `.md` extension). Caller-controlled vault contents may include a
    ///   directory named `something.md` or a broken `.md` symlink — these are
    ///   not notes. Reading their resource value and skipping non-regular entries
    ///   prevents a spurious throw and, as defense-in-depth, avoids triggering
///   the slot-release guard in `launchImport` on non-note entries. A genuinely
    ///   unreadable REGULAR `.md` file still throws — that is a real error; the
    ///   guard releases the slot via `fail()` and propagates the error to the caller.
    /// - Skips OKF navigation files (`index.md`, `log.md`) that `fromIR`
    ///   emits for progressive-disclosure nav but that `toIR` never imports
    ///   as notes (`isOKFNavigationFileName`: every trailing `.md` stripped, so
    ///   `index.md.md` is skipped while `notes.md.md` is hashed). Without this
    ///   skip the note count is inflated by one per folder and reconcile
    ///   reports every navigation file as drift.
    static func hashAllNotes(vaultURL: URL) throws -> [String: String] {
        let fm = FileManager.default
        guard let enumerator = fm.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return [:] }

        var out: [String: String] = [:]
        for case let fileURL as URL in enumerator where fileURL.pathExtension == "md" {
            // Skip non-regular .md entries (directories, symlinks, special files).
            // The enumerator prefetches .isRegularFileKey; reading it here is a
            // cache hit — no additional filesystem round-trip.
            guard let rv = try? fileURL.resourceValues(forKeys: [.isRegularFileKey]),
                  rv.isRegularFile == true else { continue }
            // Navigation files are not notes: toIR never imports them.
            if isOKFNavigationFileName(fileURL.lastPathComponent) { continue }
            let rel = relativePath(of: fileURL, under: vaultURL)
            let data = try Data(contentsOf: fileURL)
            out[rel] = sha256Hex(data)
        }
        return out
    }

    /// Lowercase hex SHA-256 of `data`.
    static func sha256Hex(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    /// Component-wise containment of resolved, standardized URLs; equality counts as within.
    static func pathIsWithin(_ candidate: URL, root: URL) -> Bool {
        let rootComponents = root.resolvingSymlinksInPath().standardizedFileURL.pathComponents
        let candidateComponents = candidate.resolvingSymlinksInPath().standardizedFileURL.pathComponents
        return candidateComponents.starts(with: rootComponents)
    }

    /// Forward-slash vault-relative path of `fileURL` under `root`. A
    /// local copy of `ObsidianAdapter`'s path logic (that helper is
    /// internal to VaultKit).
    static func relativePath(of fileURL: URL, under root: URL) -> String {
        let rootComponents = root.standardizedFileURL.pathComponents
        let fileComponents = fileURL.standardizedFileURL.pathComponents
        var i = 0
        while i < rootComponents.count, i < fileComponents.count,
              rootComponents[i] == fileComponents[i] {
            i += 1
        }
        return fileComponents[i...].joined(separator: "/")
    }
}
