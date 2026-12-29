// makeBackupFolder.swift
//
// Fenced behind MOOTX01_HARNESS_KEYFILE with `@testable import`, as CustodyScratch is: it takes
// one, and a build without the trait never compiles either.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption

/// Create the scratch backup folder 0700, as `ensureBackupFolder` does.
public func makeBackupFolder(_ s: CustodyScratch) throws {
    try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
    #expect(chmod(s.backupFolder.path, 0o700) == 0)
}

#endif
