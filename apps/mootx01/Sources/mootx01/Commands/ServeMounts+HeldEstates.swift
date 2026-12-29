// ServeMounts+HeldEstates.swift
//
// The estates a resident already serves, so `openAll` skips a mount that repeats one before
// its open. The Rust twin is `served_directory_key` and `EstateFileKey` in
// `packages/kits/AriaMcpKit/rust/src/runtime.rs`, with the same keys and the same texts.
// Nothing here opens a descriptor on any database: a repeat's open would read the header of
// a file this process already holds, and SQLite's POSIX locks are per process, so closing
// that second descriptor drops the lock the served connection holds.

#if os(macOS)
import Foundation
import GeniusLocusKit

extension ServeMounts {

    /// The served estates' directories and database files: the served estate's first, then
    /// each mount that opened. A mount naming one of them is a repeat and is skipped.
    struct HeldEstates: Sendable {
        /// What an estate is compared by: its directory, and its database file when that
        /// file exists.
        struct Identity: Sendable, Equatable {
            /// The directory, resolved through its symbolic links; a path that cannot be
            /// resolved (it does not exist yet) is kept as given.
            let directory: String
            /// The database file's key, or nil when the file does not exist yet: such a file
            /// has no identity, so its own open decides.
            let file: FileKey?
        }

        /// The identity a database file is compared by. Two keys name one file when either
        /// part matches: a symbolic link resolves to its target's path, and a hard link has
        /// its own path but the same device and inode.
        struct FileKey: Sendable, Equatable {
            /// The file's path, resolved through its symbolic links.
            let resolvedPath: String
            /// The device the file is on (`st_dev`).
            let device: dev_t
            /// The file's inode on that device (`st_ino`).
            let inode: ino_t

            func namesSameFile(as other: FileKey) -> Bool {
                (device == other.device && inode == other.inode) || resolvedPath == other.resolvedPath
            }
        }

        /// How a record's identity is read. `identity(of:)` in production; unit tests pass
        /// identities of their own, so `hold` and `repeatReason` are tested without files.
        private let identify: @Sendable (EstateRecord) -> Identity
        /// The held directories.
        private var directories: [String] = []
        /// The held database files that existed when they were held.
        private var files: [FileKey] = []

        init(identify: @escaping @Sendable (EstateRecord) -> Identity = HeldEstates.identity(of:)) {
            self.identify = identify
        }

        /// Hold `record`'s directory, and its database file when that file exists.
        mutating func hold(_ record: EstateRecord) {
            let identity = identify(record)
            directories.append(identity.directory)
            if let file = identity.file {
                files.append(file)
            }
        }

        /// Why `record` repeats a held estate, or nil when it repeats none. The directory is
        /// checked first, so a symbolic link onto a held directory is reported as a directory
        /// repeat. Each text names the mount's own path as its record names it.
        func repeatReason(of record: EstateRecord) -> String? {
            let identity = identify(record)
            if directories.contains(identity.directory) {
                return "the estate directory \(record.directory.path) is already served; an estate is served once"
            }
            if let file = identity.file, files.contains(where: { $0.namesSameFile(as: file) }) {
                return "the estate file \(record.databaseURL.path) is already served; an estate is served once"
            }
            return nil
        }

        /// The identity of `record` as the file system has it now: the only part of
        /// `HeldEstates` that touches the file system. The directory is resolved through its
        /// symbolic links; the database file is keyed only when `stat` succeeds on it. `stat`
        /// follows links and opens no descriptor.
        static func identity(of record: EstateRecord) -> Identity {
            let database = record.databaseURL
            var info = stat()
            let file = stat(database.path, &info) == 0
                ? FileKey(
                    resolvedPath: database.resolvingSymlinksInPath().path,
                    device: info.st_dev, inode: info.st_ino)
                : nil
            return Identity(directory: record.directory.resolvingSymlinksInPath().path, file: file)
        }
    }
}

#endif
