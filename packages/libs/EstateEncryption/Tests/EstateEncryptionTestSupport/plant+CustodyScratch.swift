// plant+CustodyScratch.swift
//
// The CustodyScratch form, shared by the R-78 create and directory-scan tests. CustodyScratch
// exists only behind MOOTX01_HARNESS_KEYFILE, so this file is fenced too.

#if MOOTX01_HARNESS_KEYFILE

import Foundation

/// Write `bytes` at `name` in the scratch key directory.
public func plant(_ bytes: Data, _ name: String, in s: CustodyScratch) throws {
    try bytes.write(to: s.keyDir.appendingPathComponent(name))
}

#endif
