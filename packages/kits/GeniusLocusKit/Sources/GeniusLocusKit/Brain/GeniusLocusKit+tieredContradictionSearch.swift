// GeniusLocusKit+tieredContradictionSearch.swift
// Over 150 lines: tieredContradictionSearch(...) is one function; splitting its body would be a logic change.
//
// The tiered contradiction search verb (the synthesis assembler is
// TieredContradictionCore.assembleSynthesis). One search verb, two modes:
//
//   single tier N — run ONLY that tier's lane and answer its question
//     in isolation (no cross-tier dedup: a purpose-run answers its own
//     question, so a pair that is also a tier-1 proof still appears in
//     a tier-3 run).
//   synthesis (tier == nil) — run all three lanes, then assemble:
//     duplicates promote to their highest tier, lower tiers backfill
//     from their over-fetch, and the three sections render in tier
//     order 1, 2, 3 — NEVER interleaved into one ranked list. Tiers
//     are epistemic classes, not score bands: a strong tier-3 lexical
//     cue never outranks a weak tier-1 typed proof.
//
// The tiers (SubstrateML `ConflictCueKind.contradictionTier`):
//
//   Tier 1 — typed proof. `conflictProjectionSweep`'s
//     ProvenContradiction findings (retrieval proposes; typed
//     constraints prove). No lexical score exists here — ranking is
//     recency of the most recent endpoint event.
//   Tier 2 — structural lexical cues: negation_asymmetry,
//     marker_revision, word_exclusion.
//   Tier 3 — value divergence (value_divergence): same claim shape,
//     different value.
//
// Retrieval runs ONCE per search: the tier-2 and tier-3 lanes share a
// single `contradictionCandidatePairs` pass (the hunter's retrieval,
// factored out in GeniusLocusKit+contradictionCandidatePairs.swift) — never two passes over the
// estate. Tier 1 reads the typed sweep, which is its own pure read.
//
// This surface is read-and-report ONLY: no tunnel proposals, no
// writes, no lifecycle transitions. The WRITE half lives in
// GeniusLocusKit+proposeConflictTunnels.swift (`proposeConflictTunnels` files
// tier-labeled proposals out of the same `lexicalTierScan` pass) and
// GeniusLocusKit+endorseTunnel.swift and GeniusLocusKit+objectToTunnel.swift
// (the endorse/object review ladder).

import Foundation
import LocusKit
import SubstrateML

// MARK: - Verb

public extension GeniusLocusKit {

    /// Run one tiered contradiction search over `handle`.
    ///
    /// - Parameters:
    ///   - handle: Open estate handle.
    ///   - tier: `nil` runs synthesis (all three lanes + assembler);
    ///     a specific tier runs ONLY that lane, with no cross-tier
    ///     dedup — the purpose-run answers its own question.
    ///   - topK: Findings per returned section. Clamped to
    ///     `TieredContradictionCore.topKCeiling`; non-positive returns
    ///     an empty report deterministically.
    ///   - modelID: Embedding-model partition for the lexical
    ///     retrieval's drawer-keyed lane — same contract as
    ///     `huntContradictions`.
    ///   - probeLimit: Probe budget for the lexical retrieval pass.
    ///   - now: Deterministic clock supplied by the caller (fleet
    ///     clock discipline). The search is a pure read and files
    ///     nothing, so `now` is currently unconsumed — it is part of
    ///     the signature so the ARIA seam and any future watermarking
    ///     never need a signature break.
    func tieredContradictionSearch(
        in handle: EstateHandle,
        tier: ContradictionTier? = nil,
        topK: Int = 10,
        modelID: String = "minilm-v6",
        probeLimit: Int = 50,
        now: Date
    ) async throws -> TieredContradictionReport {
        _ = now // Read-only pass — see the parameter doc above.
        let mode: TieredSearchMode = tier.map { .single($0) } ?? .synthesis
        let effectiveK = TieredContradictionCore.effectiveTopK(topK)
        guard effectiveK > 0 else { return .empty(mode: mode) }

        let runTier1 = tier == nil || tier == .typedProven
        let runLexical = tier == nil
            || tier == .lexicalStructural || tier == .lexicalValue

        // ---- Tier 1 lane: the typed proving sweep ----
        var tier1Fetched: [TierFinding] = []
        var tier1Candidates = 0
        var tier1CeilingFiltered = 0
        var sweepTruncatedBuckets = 0
        if runTier1 {
            let sweep = try await conflictProjectionSweep(in: handle)
            sweepTruncatedBuckets = sweep.truncatedBuckets
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            // Applied here to the TYPED lane's output for the same reason
            // the typed proposal loop applies it: this verb is an
            // ungranted read surface, and even a content-free finding
            // (result id + coordinate digest + endpoint ids) discloses
            // more than the renderer's redacted line for a restricted
            // pair. The ceiling compares RAW values — never a decoded
            // tier, which coerces beyond-spec raws back to normal — and
            // the sweep's ceiling already fails closed to `.secret` on
            // any unresolvable endpoint, so a hydration gap cannot pass
            // this gate. Findings that DO pass carry their ceiling
            // through unchanged for finer-grained rendering downstream.
            let eligible = sweep.proven.filter {
                $0.outcome.sourceDrawerIDs.count == 2
                    && $0.sensitivityCeilingRaw <= AdjectiveSensitivity.elevated.rawValue
            }
            tier1CeilingFiltered = sweep.proven.count - eligible.count
            tier1Candidates = eligible.count

            // Endpoint event times for recency ranking, through the
            // same hydration seam the sweep verb itself uses (one
            // batched `hydrateBodies` — no parallel read path), in the
            // same epoch-second domain (KI-003).
            let estate = try estate(for: handle)
            let endpointIDs = Array(Set(eligible.flatMap { $0.outcome.sourceDrawerIDs }))
            var eventSeconds: [String: Int64] = [:]
            if !endpointIDs.isEmpty {
                for drawer in try await estate.hydrateBodies(ids: endpointIDs) {
                    eventSeconds[drawer.id] =
                        Int64(drawer.eventTime.timeIntervalSince1970.rounded(.down))
                }
            }
            tier1Fetched = TieredContradictionCore.rankAndTrimTier1(
                eligible,
                eventTimeSecondsBySourceDrawer: eventSeconds,
                topK: TieredContradictionCore.fetchBudget(
                    for: .typedProven, topK: effectiveK))
        }

        // ---- Tiers 2/3: ONE shared lexical retrieval pass ----
        // Factored into `lexicalTierScan` (GeniusLocusKit+lexicalTierScan.swift) so the tier-2/3
        // proposal filing in `proposeConflictTunnels` classifies out of
        // the IDENTICAL pass — one retrieval, one cue screen, two
        // consumers.
        var scan = LexicalLaneScan.empty
        if runLexical {
            scan = try await lexicalTierScan(
                in: handle, modelID: modelID, probeLimit: probeLimit)
        }
        let tier2Ranked = scan.tier2Ranked
        let tier3Ranked = scan.tier3Ranked
        let tier2Candidates = scan.tier2Candidates
        let tier3Candidates = scan.tier3Candidates
        let probesScanned = scan.probesScanned
        let vectorStoreAvailable = scan.vectorStoreAvailable
        let tier2Fetched = Array(tier2Ranked.prefix(
            TieredContradictionCore.fetchBudget(for: .lexicalStructural, topK: effectiveK)))
        let tier3Fetched = Array(tier3Ranked.prefix(
            TieredContradictionCore.fetchBudget(for: .lexicalValue, topK: effectiveK)))

        let diagnostics = TieredSearchDiagnostics(
            vectorStoreAvailable: vectorStoreAvailable,
            probesScanned: probesScanned,
            sweepTruncatedBuckets: sweepTruncatedBuckets,
            tier1Candidates: tier1Candidates,
            tier2Candidates: tier2Candidates,
            tier3Candidates: tier3Candidates,
            tier1CeilingFiltered: tier1CeilingFiltered)

        switch mode {
        case .synthesis:
            let assembly = TieredContradictionCore.assembleSynthesis(
                tier1Fetched: tier1Fetched,
                tier2Fetched: tier2Fetched,
                tier3Fetched: tier3Fetched,
                topK: effectiveK)
            return TieredContradictionReport(
                mode: mode,
                tier1: assembly.tier1, tier2: assembly.tier2, tier3: assembly.tier3,
                tier1Counts: assembly.tier1Counts,
                tier2Counts: assembly.tier2Counts,
                tier3Counts: assembly.tier3Counts,
                diagnostics: diagnostics)

        case .single(let requested):
            // Purpose-run: this lane's top `topK`, NO cross-tier dedup.
            // A pair that is also a tier-1 proof still appears in a
            // tier-3 run — the caller asked "what tier-3 signals
            // exist", and hiding the pair because a stronger class
            // also holds it would answer a different question.
            let lane: [TierFinding]
            switch requested {
            case .typedProven: lane = tier1Fetched
            case .lexicalStructural: lane = tier2Fetched
            case .lexicalValue: lane = tier3Fetched
            }
            let returned = Array(lane.prefix(effectiveK))
            let laneCounts = TierLaneCounts(
                fetched: lane.count, returned: returned.count,
                promotedAway: 0, backfilled: 0)
            return TieredContradictionReport(
                mode: mode,
                tier1: requested == .typedProven ? returned : [],
                tier2: requested == .lexicalStructural ? returned : [],
                tier3: requested == .lexicalValue ? returned : [],
                tier1Counts: requested == .typedProven ? laneCounts : .zero,
                tier2Counts: requested == .lexicalStructural ? laneCounts : .zero,
                tier3Counts: requested == .lexicalValue ? laneCounts : .zero,
                diagnostics: diagnostics)
        }
    }
}
