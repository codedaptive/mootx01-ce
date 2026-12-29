// UpgradeCommand+identityKeyStore.swift
//
// The identity key store an upgrade step opens the estate with.

import Foundation
import GeniusLocusKit
import LocusKit

extension UpgradeCommand {
    /// The identity key store an upgrade step opens the estate with. The
    /// catalog decided what kind of estate this is and the kind decides every
    /// Keychain question: a registered estate resolves its Ed25519 identity
    /// per backend (nil, the Keychain for SQLite); a transient estate keeps it
    /// in memory and never touches the Keychain, so a headless sweep over
    /// scratch estates cannot stall on a consent dialog. Same rule as `serve`.
    static func identityKeyStore(for estate: EstateRecord) -> (any EstateIdentityKeyStore)? {
        estate.kind == .registered ? nil : InMemoryEstateIdentityKeyStore()
    }
}
