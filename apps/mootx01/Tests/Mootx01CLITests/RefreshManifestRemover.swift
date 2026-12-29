// RefreshManifestRemover.swift
//
// UpgradeRefreshManifestKeyOrderTests' declaration removers: the forbidden one and the
// recording one, with the paths and modes their behaviours leave.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// The remover for tests whose estate is outside the declaration repair's population: the
/// seam must never call it, so a call is a recorded failure.
func forbiddenRemover(_ record: EstateRecord) throws {
    Issue.record("the declaration repair must not fire for estate '\(record.name)'")
}

/// A recording remover standing in for the catalog's `removeManifest`. Counting calls shows
/// whether the repair fired. What it does on a call is its `Behavior`.
final class RefreshManifestRemover: @unchecked Sendable {
    /// What one call does to the manifest.
    enum Behavior {
        /// Delete the manifest file, as the real removal does for an estate whose database
        /// file is absent.
        case deletes
        /// Throw without touching the manifest, as a removal that cannot write would.
        case fails
        /// Return without deleting, simulating an unconfirmable removal. The catalog instead
        /// refuses, with `recordMismatch`, a record that differs from the registered one.
        case returnsWithoutDeleting
        /// Delete the manifest file, then leave a symbolic link to a path that does not exist
        /// where it was. A check that follows links (`FileManager.fileExists`) would call the
        /// manifest gone; lstat sees the link.
        case leavesADanglingLink
        /// Return without deleting, after making the estate directory unsearchable (mode
        /// 0000), so an lstat of the manifest path fails with a permission error and cannot
        /// confirm the removal. The test restores the mode before it reads the directory.
        case leavesTheDirectoryUnsearchable
    }

    private let lock = NSLock()
    private let behavior: Behavior
    private var calls = 0

    init(_ behavior: Behavior = .deletes) {
        self.behavior = behavior
    }

    var callCount: Int { lock.withLock { calls } }

    func remove(_ record: EstateRecord) throws {
        lock.withLock { calls += 1 }
        switch behavior {
        case .deletes: try FileManager.default.removeItem(at: record.manifestURL)
        case .fails: throw RefreshManifestStubFailure.removalRefused
        case .returnsWithoutDeleting: return
        case .leavesADanglingLink:
            try FileManager.default.removeItem(at: record.manifestURL)
            try FileManager.default.createSymbolicLink(
                at: record.manifestURL, withDestinationURL: refreshManifestDanglingTarget(of: record))
        case .leavesTheDirectoryUnsearchable:
            try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: record.directory.path)
        }
    }
}

/// The path the dangling link points at: inside the estate directory, never created.
func refreshManifestDanglingTarget(of record: EstateRecord) -> URL {
    record.directory.appendingPathComponent("nowhere", isDirectory: false)
}

/// Make the estate directory searchable again (mode 0755), so the test can read it and the
/// scratch tree can be removed.
func restoreSearchable(_ record: EstateRecord) {
    try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: record.directory.path)
}

#endif
