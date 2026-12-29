// isRealExportDirectory.swift
//
// The export job's check that its destination directory is still the real
// directory the user granted.

import Foundation

/// True only when `url.path` names an existing directory whose final
/// component is not a symbolic link.
///
/// The export job calls this just before writing: the user-granted directory
/// may have been removed or replaced between plan and job, and VaultKit's
/// ExchangeAdapter creates missing parent directories and follows a symlink,
/// so the job refuses first. `attributesOfItem` does not follow a final
/// symlink, so a link reports `.typeSymbolicLink`. Symlinks in parent
/// components (macOS `/var` -> `/private/var`) are left unresolved on purpose:
/// only the granted directory itself is checked.
func isRealExportDirectory(_ url: URL) -> Bool {
    guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path) else {
        return false
    }
    return attributes[.type] as? FileAttributeType == .typeDirectory
}
