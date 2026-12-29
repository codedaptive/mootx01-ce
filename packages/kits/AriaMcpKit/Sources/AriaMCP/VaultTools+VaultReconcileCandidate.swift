// VaultTools+VaultReconcileCandidate.swift
// One changed or needs-review note surfaced by reconcile.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import VaultKit

extension VaultTools {

    struct VaultReconcileCandidate: Sendable, Equatable {
        let stableSourceKey: String
        let vaultPath: String
        let sha256: String
    }
}
