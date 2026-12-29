// EstateOpenPosture+KeyOrigin.swift
//
// How the key of an encrypted posture was reached.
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

    /// How the key that goes with an encrypted posture was reached: created by
    /// this call, or already held. Returned by the `...WithKeyOrigin` forms so a
    /// caller can log which one happened.
    ///
    /// The four cases match the Rust port's `EstateOpenPostureKeyOrigin` exactly
    /// (R-102, point 3). Swift produces only `.minted` and `.existing`: Keychain
    /// custody keeps no backup record (R-12), so there is no backup to recreate
    /// or restore a key from, and the two backup cases are never returned here.
    public enum KeyOrigin: Equatable, Sendable {
        /// This call created the estate's first key. Only the first-key mint
        /// returns this; a probe or a read never does.
        case minted
        /// A key already held for the estate was used: found by a probe, by the
        /// any-group read, by the read after a duplicate-item race, or, in a
        /// harness build, at the harness key path.
        case existing
        /// The key was recreated from a backup because the key file was absent.
        /// The Swift port never returns this (no backup record, R-12); the Rust
        /// port does.
        case recreatedFromBackup
        /// The key was restored from a backup because the key file was present
        /// but unusable. The Swift port never returns this (no backup record,
        /// R-12); the Rust port does.
        case restoredFromBackup
    }
}
