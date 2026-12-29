// CommunityTransferCoordinator+FileName.swift
// Validation of a caller-supplied export file name against the granted directory.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Transfer")

extension CommunityTransferCoordinator {
    // MARK: - File name validation

    /// Validate a caller-supplied export file name against the granted destination directory.
    ///
    /// A caller-supplied `fileName` used in `appendingPathComponent` can escape the
    /// bookmark-granted directory if it contains '..' components or path separators.
    /// This function enforces that the resolved output file is a DIRECT child of `dirURL`.
    ///
    /// Rejected inputs, each answered with a contract reason code:
    ///   • Empty name → "input-malformed"
    ///   • Name containing '/' or backslash (explicit separator injection) → "input-malformed"
    ///   • Name equal to '.' or '..' (current/parent directory) → "input-malformed"
    ///   • Resolved file URL whose parent directory differs from `dirURL` after
    ///     standardization → "destination-forbidden". The checks above leave no input
    ///     that reaches this branch; it stays as a defence on the resolved path.
    ///
    /// Returns: `nil` if valid; the reason code if invalid.
    func validateFileName(_ name: String, relativeTo dirURL: URL) -> String? {
        // Reject empty names.
        guard !name.isEmpty else {
            log.error("validateFileName: empty fileName rejected")
            return "input-malformed"
        }
        // Reject explicit path separator injection — these prevent clean resolution.
        guard !name.contains("/"), !name.contains("\\") else {
            log.error("validateFileName: fileName contains path separator — rejected")
            return "input-malformed"
        }
        // Reject bare directory references.
        guard name != ".", name != ".." else {
            log.error("validateFileName: fileName is '.' or '..' — rejected")
            return "input-malformed"
        }
        // Resolve and verify the file's parent is exactly the granted directory.
        // appendingPathComponent is used here to match the real usage site; standardized
        // resolves any remaining '..' components introduced by the OS.
        //
        // Compare using .path (not URL equality) to normalize trailing slashes:
        // URL equality is slash-sensitive ("dir/" ≠ "dir"), but the bookmark may
        // be a FILE url whose standardized form has no trailing slash, while
        // deletingLastPathComponent().standardized adds one. .path strips trailing
        // slashes consistently on both sides.
        let resolved = dirURL.appendingPathComponent(name).standardized
        let resolvedParentPath = resolved.deletingLastPathComponent().standardized.path
        guard resolvedParentPath == dirURL.standardized.path else {
            // No input reaches this today (the checks above admit one plain component); it stays because containment rests on Foundation's resolution.
            log.error("validateFileName: resolved path escapes granted directory — rejected")
            return "destination-forbidden"
        }
        return nil
    }
}
