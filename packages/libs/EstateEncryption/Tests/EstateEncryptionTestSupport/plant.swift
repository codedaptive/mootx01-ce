// plant.swift
//
// The URL form, shared by the pre-encryption orphan tests and PublicEncryptedEstateScanTests.

import Foundation

/// Write `bytes` as the entry `name` directly inside `dir`.
public func plant(_ bytes: Data, _ name: String, in dir: URL) throws {
    try bytes.write(to: dir.appendingPathComponent(name))
}
