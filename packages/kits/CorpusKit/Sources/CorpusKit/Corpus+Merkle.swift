// Corpus+Merkle.swift
//
// Merkle attestation: per-corpus and estate-level corpus Merkle roots.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    // MARK: - Merkle attestation

    /// Per-corpus Merkle root for a given source.
    /// Returns `MerkleRoot.empty` when no metadata row exists.
    public func corpusMerkleRoot(for sourceID: String) async throws -> MerkleRoot {
        try await bundleStore.corpusMerkleRoot(for: sourceID)
    }

    /// Estate-level corpus Merkle root — interior hash over all per-corpus roots.
    /// Returns `MerkleRoot.empty` when no corpora exist.
    public func globalCorpusMerkleRoot() async throws -> MerkleRoot {
        try await bundleStore.globalCorpusMerkleRoot()
    }
}
