// VaultTools+VaultStatusSnapshot.swift
// The vault status snapshot and the read that builds it.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import VaultKit

extension VaultTools {

    struct VaultStatusSnapshot: Sendable, Equatable {
        let path: String
        let manifest: VaultExportManifest?
    }

    /// Report manifest presence and, when present, its header. Pure
    /// filesystem read — mutates nothing.
    static func statusSnapshot(vaultURL: URL) throws -> VaultStatusSnapshot {
        .init(path: vaultURL.path, manifest: try VaultExportManifest.read(vaultURL: vaultURL))
    }
}
