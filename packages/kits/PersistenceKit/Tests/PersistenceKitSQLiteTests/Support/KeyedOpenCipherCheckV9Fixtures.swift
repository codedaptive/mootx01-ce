// KeyedOpenCipherCheckV9Fixtures.swift
// KeyedOpenCipherCheckTests setup: the V9 auto-extension that denies PRAGMA cipher_status.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

// The extension registration is process-wide, but only V9's marker basename
// gets an authorizer. Concurrent tests, including key-pragma denial, keep theirs.
func installV9CipherStatusPragmaDenial(
    _ db: OpaquePointer?,
    _: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?,
    _: UnsafeRawPointer?
) -> Int32 {
    guard let path = sqlite3_db_filename(db, "main"),
          String(cString: path).hasSuffix("/v9-cipher-status-failure.sqlite") else {
        return SQLITE_OK
    }
    return sqlite3_set_authorizer(db, { _, action, name, _, _, _ in
        if action == SQLITE_PRAGMA, let name, String(cString: name) == "cipher_status" {
            return SQLITE_DENY
        }
        return SQLITE_OK
    }, nil)
}
