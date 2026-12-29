// DatasetTools+ResolveCSVPath.swift
// Security and size checks for a caller-supplied csv_path.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    // MARK: - CSV path resolution

    /// Resolve, security-check, and size-check a caller-supplied csv_path.
    ///
    /// Security rules:
    ///   1. Canonicalize: `URL.resolvingSymlinksInPath()` follows all symlinks
    ///      to get the real path. The RESOLVED path is what we check and record —
    ///      symlinks to regular files are accepted; symlinks to directories or
    ///      devices are rejected.
    ///   2. Regular file: must be a regular file (not a directory, device, pipe,
    ///      or broken symlink). Checked via FileManager.attributesOfItem.
    ///   3. Size cap: file size must be ≤ csvPathSizeCapBytes (100 MiB). Checked
    ///      before reading to avoid loading an unexpectedly large file into memory.
    ///
    /// Returns the resolved (canonical) absolute path string.
    static func resolveCSVPath(_ raw: String) throws -> String {
        // 1. Canonicalize to resolve all symlink chains.
        let url = URL(fileURLWithPath: raw).resolvingSymlinksInPath()
        let resolvedPath = url.path

        // 1.5. Import-root confinement.
        //
        // After canonicalization (symlinks resolved, relative components collapsed),
        // the path MUST lie inside the allowed import root. This prevents a
        // prompt-injected client from reading arbitrary filesystem locations such
        // as /etc/passwd by supplying a relative path or a symlink that escapes
        // the intended directory.
        //
        // Root resolution: the current user's home directory is the root, and it
        // is not configurable. `NSHomeDirectory()` is used rather than
        // `FileManager.homeDirectoryForCurrentUser` because the latter is
        // unavailable on iOS; `NSHomeDirectory()` is cross-platform and returns
        // the same path on the (non-sandboxed) macOS server while returning the
        // app's sandbox container on iOS — the correct import root per platform.
        // Compare resolved, standardized URL path components so that
        // "/vault-evil/file" cannot match a "/vault" root.
        let rawImportRoot = NSHomeDirectory()
        let importRootURL = URL(fileURLWithPath: rawImportRoot).resolvingSymlinksInPath()
        let importRoot = importRootURL.path
        guard VaultTools.pathIsWithin(url, root: importRootURL) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path must be inside the allowed import " +
                "root (\(importRoot)): \(resolvedPath)")
        }

        let fm = FileManager.default
        guard fm.fileExists(atPath: resolvedPath) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path does not exist: \(resolvedPath)")
        }

        // 2. Check that the resolved path is a regular file.
        let attrs: [FileAttributeKey: Any]
        do {
            attrs = try fm.attributesOfItem(atPath: resolvedPath)
        } catch {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: cannot read csv_path attributes: " +
                error.localizedDescription)
        }
        guard let fileType = attrs[.type] as? FileAttributeType,
              fileType == .typeRegular else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path must be a regular file " +
                "(not a directory, device, or non-file symlink target): \(resolvedPath)")
        }

        // 3. Size cap: reject before reading to avoid loading a very large file.
        // FileAttributeKey.size returns Int on 64-bit platforms; cast to Int64 safely.
        let fileSize = (attrs[.size] as? Int64) ?? Int64((attrs[.size] as? Int) ?? 0)
        if fileSize > csvPathSizeCapBytes {
            let capMiB = csvPathSizeCapBytes / 1_048_576
            let fileMiB = Double(fileSize) / 1_048_576.0
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path exceeds size cap " +
                "(\(String(format: "%.1f", fileMiB)) MiB > \(capMiB) MiB limit): " +
                resolvedPath)
        }

        return resolvedPath
    }
}
