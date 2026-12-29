// EstateOpenPosture+FileState.swift
//
// Classification of the estate file by its header.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    /// What a file at a given path is: absent, plaintext SQLite, or ciphertext.
    public typealias FileState = EstateEncryptionMigrator.EstateFileState

    /// The plaintext SQLite file magic, 16 bytes.
    public static var plaintextSQLiteMagic: [UInt8] { EstateEncryptionMigrator.plaintextSQLiteMagic }

    /// Classify the estate file at `url` by its header. Forwards to
    /// EstateEncryption, the single classifier for estate files.
    public static func fileState(at url: URL) -> FileState {
        EstateEncryptionMigrator.detectEstateFileState(at: url)
    }
}
