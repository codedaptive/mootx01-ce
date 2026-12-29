// assertNothingWritten.swift
//
// Shared by the R-78 create tests.
// Fenced behind MOOTX01_HARNESS_KEYFILE, as CustodyScratch is: it takes one, and a
// build without the trait never compiles either.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing

/// A refused create writes nothing: no key file, no backup record, no backup folder.
public func assertNothingWritten(_ s: CustodyScratch) {
    #expect(!entryExists(s.keyURL), "no key file")
    #expect(!entryExists(s.recordURL), "no backup record")
    #expect(!entryExists(s.backupFolder), "no backup folder")
}

#endif
