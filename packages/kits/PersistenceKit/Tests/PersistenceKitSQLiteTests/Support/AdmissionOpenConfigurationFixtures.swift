// AdmissionOpenConfigurationFixtures.swift
// AdmissionOpenTests setup: the full-database key, the plaintext magic and the estate configuration.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

// MARK: - Fixtures and readers

/// A 32-byte full-database key for the keyed (Mode 3) cases.
let fullDatabaseKey = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 29 &+ 3) })

/// The key as the 64-character hex that `PRAGMA key = "x'<hex>'"` takes.
let fullDatabaseKeyHex = fullDatabaseKey.map { String(format: "%02x", $0) }.joined()

/// The 16-byte magic at the start of a plaintext SQLite file.
let admissionOpenPlaintextMagic = Data("SQLite format 3\0".utf8)

/// A configuration for the file at `url`. `keyed` selects a configured
/// full-database key; the busy timeout is 5 s, the backend default.
func admissionOpenConfiguration(_ url: URL, keyed: Bool = false) -> EstateConfiguration {
    if keyed {
        return EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            encryptionConfig: .fullDatabase(key: fullDatabaseKey))
    }
    return EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
}
