// VaultTools+VaultReconcileSnapshot.swift
// The typed result of a vault reconcile.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import VaultKit

extension VaultTools {

    struct VaultReconcileSnapshot: Sendable, Equatable {
        let added: [String]
        let modified: [String]
        let deleted: [String]
        let candidates: [VaultReconcileCandidate]
        let missing: [String]
        let importSetCount: Int
        let candidateCount: Int
        let applied: Bool
        let importReport: ImportReport?
        let manifestWasLegacy: Bool
        let restampedCount: Int?
    }
}
