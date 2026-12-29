import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge's per-lineage sensitivity and exportability snapshots of the estate, taken before an import writes.
extension PalaceBridge {

    // MARK: - Snapshot helpers (mirrors VaultBridge private helpers)

    /// Snapshot of the highest sensitivity tier per lineage, the floor the
    /// no-downgrade guard compares a reimport against.
    ///
    /// - Parameter now: the caller's instant for the recall frame; no clock
    ///   is read inside.
    func existingSensitivityByLineage(
        handle: EstateHandle,
        now: Date
    ) async throws -> [UUID: AdjectiveSensitivity] {
        let drawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [
                    .currentlyBelieve,
                    .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                    .any([.trustworthy, .requiresConfirmation]),
                    // Explicit ceiling so restricted/secret drawers are visible;
                    // without it the evaluator's implicit floor hides them.
                    .sensitivityAtMost(.secret),
                ],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        var map: [UUID: AdjectiveSensitivity] = [:]
        for drawer in drawers {
            let tier = drawer.adjectiveSensitivity
            if let current = map[drawer.lineageID] {
                if tier.rawValue > current.rawValue { map[drawer.lineageID] = tier }
            } else {
                map[drawer.lineageID] = tier
            }
        }
        return map
    }

    /// Snapshot of the most recently imported exportability per lineage, used by
    /// the content-idempotent skip guard to detect exportability-only changes
    /// (e.g. public → private) that must not be suppressed.
    ///
    /// Uses the same recall frame as `existingSensitivityByLineage`. Ordered
    /// newest-first (`byEventTimeDesc`); first-wins gives the most recent
    /// exportability per lineage — the value a reimport would supersede.
    ///
    /// - Parameter now: the caller's instant for the recall frame; no clock
    ///   is read inside.
    func existingExportabilityByLineage(
        handle: EstateHandle,
        now: Date
    ) async throws -> [UUID: AdjectiveExportability] {
        let drawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [
                    .currentlyBelieve,
                    .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                    .any([.trustworthy, .requiresConfirmation]),
                    // Explicit ceiling so restricted/secret drawers are visible;
                    // without it the evaluator's implicit floor hides them.
                    .sensitivityAtMost(.secret),
                ],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        var map: [UUID: AdjectiveExportability] = [:]
        for drawer in drawers {
            // First-wins (newest-first ordering) captures the most recent
            // exportability per lineage — the value a reimport would supersede.
            if map[drawer.lineageID] == nil {
                map[drawer.lineageID] = drawer.exportability
            }
        }
        return map
    }
}
