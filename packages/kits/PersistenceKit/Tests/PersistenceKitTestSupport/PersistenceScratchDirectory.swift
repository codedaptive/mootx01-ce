// PersistenceScratchDirectory.swift
//
// One scratch directory per test case, removed when the case ends, pass or
// fail, so a test that writes estate files (the database, its -wal/-shm
// sidecars, shards, key files) leaves nothing in the temporary directory.
//
// A suite opts in with `@Suite(.persistenceScratchDirectory)` (or a single
// test with `@Test(.persistenceScratchDirectory)`); its helpers then take their
// file locations from `PersistenceScratchDirectory.url(_:)`. The names carry
// the `Persistence` prefix because this product is public to downstream test
// targets, and SynapseKit and CorpusKit test targets that import it declare
// their own `ScratchDirectory` and `.scratchDirectory`; an unprefixed name here
// makes their `.scratchDirectory` ambiguous and stops them compiling.
// Calling `url(_:)` outside such a scope records an issue
// and returns a path under `/dev/null`, so nothing can be written there and
// nothing is left behind.

import Foundation
import Testing

/// The running test case's scratch directory.
public enum PersistenceScratchDirectory {
    /// The directory the `.persistenceScratchDirectory` trait made for the running test
    /// case, or nil outside one.
    @TaskLocal public static var current: URL?

    /// `name` inside the running test case's scratch directory. Names are
    /// unique per call by default (a UUID is appended before the extension),
    /// so a helper called twice in one test gets two files. Outside a
    /// `.persistenceScratchDirectory` scope this records an issue and returns a path
    /// under `/dev/null`: `/dev/null` is not a directory, so creating the file
    /// or its parent fails and nothing is written. A plain temporary path
    /// would not do, because `SQLiteStorage` creates missing parent
    /// directories and the file would outlive the test.
    public static func url(_ name: String, unique: Bool = true) -> URL {
        let file: String
        if unique {
            let base = (name as NSString).deletingPathExtension
            let ext = (name as NSString).pathExtension
            file = ext.isEmpty ? "\(base)-\(UUID().uuidString)" : "\(base)-\(UUID().uuidString).\(ext)"
        } else {
            file = name
        }
        guard let current else {
            Issue.record("PersistenceScratchDirectory.url(\"\(name)\") outside a .persistenceScratchDirectory test or suite")
            return URL(fileURLWithPath: "/dev/null/pk-unscoped").appendingPathComponent(file)
        }
        return current.appendingPathComponent(file)
    }

    /// A fresh subdirectory of the running test case's scratch directory.
    public static func directory(_ name: String) throws -> URL {
        let dir = url(name)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}
