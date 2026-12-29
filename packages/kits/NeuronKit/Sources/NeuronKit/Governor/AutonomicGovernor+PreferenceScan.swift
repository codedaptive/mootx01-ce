// AutonomicGovernor+PreferenceScan.swift
//
// The preference producer duty of `AutonomicGovernor` (AutonomicGovernor.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

extension AutonomicGovernor {
    // MARK: - Preference producer duty

    /// Upper bound on recall traces fed to one preference fit: the most recent 1,000 by `recalledAt`.
    internal static let preferenceTracesWindowLimit = 1_000

    /// Fit per-drawer Bradley-Terry preference strengths from the estate's
    /// recall-trace reward history and register them as a `PreferenceStore`,
    /// taking the `unionBest` / `matrixAware` recall `preference` score column
    /// from dark to live.
    ///
    /// Math ownership (I-17): this duty owns NO fitting math. The Bradley-Terry
    /// preference fit is the conformance-gated SubstrateML primitive surfaced by
    /// `NeuronKit.learnedPreference` (the `Bias` lens, anchor reduction); the duty
    /// only shapes the outcomes and caches the strengths.
    ///
    /// - Parameters:
    ///   - kit:    The live GeniusLocusKit actor.
    ///   - handle: The estate to score.
    ///   - now:    Injected instant (determinism requirement).
    public static func preferenceScan(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws {
        // Skip the full-history trace load and Bradley-Terry refit when no new
        // audit events exist since the last scan.
        //
        // Strategy: persist fitted scores + audit-event-
        // count watermark through `kit.setMeta(in:key:value:)`. On each cadence, check the watermark first
        // (one O(1) COUNT(*) call). When unchanged, re-register the cached preference
        // scores and return immediately — the `preference` recall column keeps serving
        // correct values with zero trace load.
        //
        // When changed: fit over the most-recent `preferenceTracesWindowLimit` traces.
        // The read uses `since: .distantPast` and the result is suffix-capped, so the
        // read loads the full trace history and the cap bounds only the fitting input.
        // The fitted strengths are persisted after each compute so process restarts
        // reuse them without a refit.
        let savedCountRaw = try await kit.meta(in: handle, key: NeuronKitManifestKey.preferenceCount)
        let savedCount: Int? = savedCountRaw.flatMap { Int($0) }

        // Audit-only watermark — intentionally NOT the composite topology-change
        // signature. Preferences model recall-trace reward history, which is driven
        // by drawer captures (audited). Tunnel and KG-fact writes do not affect the
        // recall_trace table, so audit-only is correct and sufficient here; the
        // composite signature would cause harmless but wasteful spurious recomputes.
        let changed = try await kit.hasAuditGrown(for: handle, since: savedCount)
        if !changed,
           let scoresJSON = try await kit.meta(in: handle, key: NeuronKitManifestKey.preferenceScores),
           let scoresData = scoresJSON.data(using: .utf8),
           let cachedScores = try? JSONDecoder().decode([String: Float].self, from: scoresData),
           !cachedScores.isEmpty {
            await kit.registerPreferenceStore(PreferenceCache(scores: cachedScores), for: handle)
            return
        }

        let allTraces = try await kit.recentRecallTraces(
            in: handle, since: .distantPast, now: now)
        let records = PreferenceOutcomes.fitterRecords(traces: allTraces)

        let strengths = try NeuronKit.learnedPreference(
            records: records.map {
                (label: $0.label, endorsements: $0.endorsements, dismissals: $0.dismissals)
            }, now: now)

        var scores: [String: Float] = Dictionary(minimumCapacity: strengths.count)
        for strength in strengths {
            scores[strength.label] = Float(strength.strength)
        }

        await kit.registerPreferenceStore(PreferenceCache(scores: scores), for: handle)

        // Persist scores + watermark for the next cadence invocation.
        let currentCount = try await kit.auditEventCount(for: handle)
        if let scoresData = try? JSONEncoder().encode(scores),
           let scoresJSON = String(data: scoresData, encoding: .utf8) {
            try await kit.setMeta(in: handle, key: NeuronKitManifestKey.preferenceScores, value: scoresJSON)
        }
        try await kit.setMeta(
            in: handle, key: NeuronKitManifestKey.preferenceCount, value: String(currentCount))
    }
}
