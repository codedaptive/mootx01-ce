// ServeMounts+Prepared.swift
//
// ServeMounts.Prepared and the registered-mount identity key store override for tests.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    // MARK: - Posture and open

    /// The identity key store a registered mount opens with. Every mount is a registered
    /// estate, and a registered estate federates, so its open reads (and on a first
    /// federation writes) its Ed25519 identity key. Exists for tests, which bind an
    /// `InMemoryEstateIdentityKeyStore` so a mount opened in this process never reaches the
    /// login Keychain. Production leaves it nil, and nil selects the Keychain, LocusKit's
    /// default for an on-disk estate.
    @TaskLocal static var registeredIdentityKeyStoreOverride: (any EstateIdentityKeyStore)?

    /// A mounted estate whose at-rest posture is resolved and whose notices are printed,
    /// ready to open.
    struct Prepared: Sendable {
        /// The mounted estate's catalog record.
        let record: EstateRecord
        /// The mount is one of the recorded mounts this serve applies (`Planned.recorded`).
        let recorded: Bool
        /// A `--mount` argument names the mount (`Planned.flagged`).
        let flagged: Bool
        /// The resolved on-disk encryption posture.
        let encryption: EstateEncryptionConfig
        let declaration: EstateManifest.Encryption?
    }
}

#endif
