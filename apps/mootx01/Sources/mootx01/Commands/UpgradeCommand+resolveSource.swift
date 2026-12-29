// UpgradeCommand+resolveSource.swift
//
// The validation of the explicit `--from` binary path.

import ArgumentParser
import Foundation

extension UpgradeCommand {
    /// Validate the explicit `--from` path. A bare `mootx01 upgrade` takes the
    /// verified remote path, and developers name their build explicitly with `--from`.
    func resolveSource(cwd: URL) throws -> String {
        guard let explicit = from else {
            throw ValidationError("resolveSource requires --from (remote path handles the default)")
        }
        let url = URL(fileURLWithPath: explicit, relativeTo: cwd).standardizedFileURL
        // `isExecutableFile` is true for any directory (the search bit), so a
        // directory such as a repository root would pass and be copied whole
        // over the installed binary; the source must be a regular executable.
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: url.path, isDirectory: &isDirectory),
              !isDirectory.boolValue,
              FileManager.default.isExecutableFile(atPath: url.path) else {
            throw ValidationError("Binary not found or not an executable file: \(url.path)")
        }
        return url.path
    }
}
