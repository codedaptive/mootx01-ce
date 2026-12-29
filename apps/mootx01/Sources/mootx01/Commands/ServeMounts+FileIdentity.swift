// ServeMounts+FileIdentity.swift
//
// ServeMounts.FileIdentity and the removal of the files a failed mount open created.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// Which file is at a path: the device and inode `lstat` reports for it, so a symbolic
    /// link is its own file and is not followed. Equality compares these two attributes;
    /// it is not an atomic removal guard. A replacement while the original file is still
    /// open has another inode; after it closes, an inode can be reused.
    struct FileIdentity: Equatable, Sendable {
        /// The device the file is on (`st_dev`).
        let device: dev_t
        /// The file's inode on that device (`st_ino`).
        let inode: ino_t

        /// The identity of whatever is at `url` now, or nil when nothing is or `lstat` fails.
        static func of(_ url: URL) -> FileIdentity? {
            var info = stat()
            guard lstat(url.path, &info) == 0 else { return nil }
            return FileIdentity(device: info.st_dev, inode: info.st_ino)
        }
    }

    /// Remove the files a failed open of `record` created (R-301: nothing is written for a
    /// failed mount). Called after the open's storage is closed. This open created the
    /// database only when it was not there before the open (`existedBefore`), this open's
    /// own `Estate.create` returned (`createdIdentity`, read right then) and the file at the
    /// database path is still that one (its identity, read again here, is equal). Then the
    /// database is removed, and each sidecar that was not there before the open. Otherwise
    /// nothing is removed: not a file that was there before the open, not a database whose
    /// create never returned, and not one another process removed or replaced since, nor
    /// the sidecars beside it. A file already gone is not a failure. A removal that fails is
    /// printed on stderr, one line naming the mount and the error, and the caller still
    /// skips the mount with the open's own error.
    ///
    /// The identity is compared once, right before the removals. A path cannot be removed
    /// on the condition of its identity, so a replacement that lands between that compare
    /// and the removal is not seen.
    ///
    /// - Parameters:
    ///   - record: The mount's catalog record.
    ///   - existedBefore: The files of `databaseFiles(of:)` that were there before the open.
    ///   - createdIdentity: The database's identity read right after this open's
    ///     `Estate.create` returned; nil when the open did not create the estate or the
    ///     create threw.
    static func removeFilesCreated(
        by record: EstateRecord, existedBefore: Set<URL>, createdIdentity: FileIdentity?
    ) {
        guard let createdIdentity, !existedBefore.contains(record.databaseURL),
              FileIdentity.of(record.databaseURL) == createdIdentity else { return }
        var failures: [String] = []
        for url in databaseFiles(of: record) where !existedBefore.contains(url) && fileIsPresent(url) {
            do {
                try FileManager.default.removeItem(at: url)
            } catch let error as CocoaError where error.code == .fileNoSuchFile {
                // Gone between the check and the removal: nothing is left, so nothing failed.
                continue
            } catch {
                failures.append("\(error)")
            }
        }
        if !failures.isEmpty {
            Logging.stderr.log(
                "mootx01 serve: estate '\(record.name)': a file its failed open created was not removed: \(failures.joined(separator: "; "))")
        }
    }
}

#endif
