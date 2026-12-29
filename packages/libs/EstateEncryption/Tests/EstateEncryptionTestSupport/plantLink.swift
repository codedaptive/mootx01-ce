// plantLink.swift
//
// Shared by the R-78 create tests.
// Fenced behind MOOTX01_HARNESS_KEYFILE, as CustodyScratch is: it takes one, and a
// build without the trait never compiles either.

#if MOOTX01_HARNESS_KEYFILE

import Foundation

/// Make `name` in the scratch key directory a symbolic link to `target`, which is
/// also in the key directory and is named by its path relative to it.
public func plantLink(named name: String, to target: String, in s: CustodyScratch) throws {
    try FileManager.default.createSymbolicLink(
        at: s.keyDir.appendingPathComponent(name),
        withDestinationURL: s.keyDir.appendingPathComponent(target))
}

#endif
