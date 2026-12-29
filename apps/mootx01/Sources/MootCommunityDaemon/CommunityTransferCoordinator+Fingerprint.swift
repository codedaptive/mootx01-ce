// CommunityTransferCoordinator+Fingerprint.swift
// The occupied-lineage snapshot and its SHA-256 estate fingerprint.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

extension CommunityTransferCoordinator {
    // MARK: - Estate fingerprint

    /// Compute the set of all occupied lineage IDs (active + withdrawn + erased).
    ///
    /// Mirrors JsonImportBridge.occupiedLineageIDs (which is internal to VaultKit).
    /// Called for both plan-time fingerprint computation and plan-stale detection.
    /// Both recalls run at the caller's `now` (GENIUSLOCUSKIT_SPEC I-8).
    func occupiedLineageSet(now: Date) async throws -> Set<UUID> {
        let active = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [
                    .currentlyBelieve,
                    .any([.trustworthy, .requiresConfirmation]),
                    .sensitivityAtMost(.secret),
                ],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        let withdrawn = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.usedToBelieve],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        let erased = try await kit.tombstonedLineageIDs(handle)
        return Set(active.map(\.lineageID))
            .union(withdrawn.map(\.lineageID))
            .union(erased)
    }

    /// SHA-256 of sorted occupied lineage UUIDs → hex string.
    ///
    /// A single new record added to the estate changes the fingerprint.
    func estateFingerprint(occupied: Set<UUID>) -> String {
        let sorted = occupied.map { $0.uuidString.lowercased() }.sorted()
        let data = sorted.joined(separator: ",").data(using: .utf8) ?? Data()
        return SHA256.hash(data: data).compactMap { String(format: "%02x", $0) }.joined()
    }
}
