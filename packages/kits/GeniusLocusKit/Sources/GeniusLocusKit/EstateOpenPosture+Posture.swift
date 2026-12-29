// EstateOpenPosture+Posture.swift
//
// Which branch of the open rule an open took.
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

    /// Which branch of the rule an open took, so a caller can log it.
    public enum Posture: Equatable, Sendable {
        /// No file yet: a key was provisioned and the estate will be created encrypted.
        case newEncrypted
        /// No file yet; the estate will be created plaintext because it is transient or
        /// its manifest declares plaintext. A registered estate can be encrypted later
        /// through `mootx01 upgrade`.
        case newPlaintextDeclared
        /// The file is already encrypted and its existing key was loaded.
        case existingEncrypted
        /// The file is plaintext and stays plaintext.
        case existingPlaintext
        /// The manifest records encryption off: the estate opens with no key,
        /// and none is loaded or minted.
        case off
    }
}
