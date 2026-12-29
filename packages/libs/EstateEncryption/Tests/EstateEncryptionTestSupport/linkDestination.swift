// linkDestination.swift
//
// Shared by the R-78 create tests.
// Fenced behind MOOTX01_HARNESS_KEYFILE, as CustodyScratch is: it takes one, and a
// build without the trait never compiles either.

#if MOOTX01_HARNESS_KEYFILE

import Foundation

/// The path the link `name` in the scratch key directory still points at. It reads
/// the link itself, so a refusal that followed or replaced it would show here.
public func linkDestination(_ s: CustodyScratch, _ name: String) throws -> String {
    try FileManager.default.destinationOfSymbolicLink(
        atPath: s.keyDir.appendingPathComponent(name).path)
}

#endif
