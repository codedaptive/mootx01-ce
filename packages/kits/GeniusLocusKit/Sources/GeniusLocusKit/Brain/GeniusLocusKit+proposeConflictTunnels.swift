import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Run one typed sweep PLUS the shared lexical pass and file
    /// PROPOSED `contradicts` tunnels at every tier that survives the
    /// decline matrix (GeniusLocusKit+declineMatrixSuppresses.swift header: TIER-LABELED FILING). `now` is the
    /// filing instant (determinism discipline).
    ///
    /// - Parameters:
    ///   - registry: typed rule registry for the tier-1 sweep.
    ///   - modelID / probeLimit: the lexical retrieval's parameters —
    ///     same contract as `tieredContradictionSearch`.
    ///   - lexicalTopK: per-lane filing budget for tiers 2/3, clamped
    ///     by `TieredContradictionCore.effectiveTopK` and expanded by
    ///     the lane's fetch budget (2×/3×) exactly like the search
    ///     verb. 0 disables lexical filing.
    ///   - now: The caller's filing instant for every proposed tunnel.
    func proposeConflictTunnels(
        in handle: EstateHandle,
        registry: ConflictRuleRegistry = .v01,
        modelID: String = "minilm-v6",
        probeLimit: Int = 50,
        lexicalTopK: Int = 10,
        now: Date
    ) async throws -> ConflictTunnelProposalReport {
        let sweep = try await conflictProjectionSweep(in: handle, registry: registry)
        let estate = try estate(for: handle)

        // Dedup state: live pairs (any label family — a live claim is a
        // live claim) and the withdrawn history per pair WITHIN the
        // matrix label families (tier + full label; `hunter:` labels
        // classify nil and stay outside — see the GeniusLocusKit+declineMatrixSuppresses.swift header).
        //
        // Pair keys are the LOWERCASE-CANONICAL `TieredContradictionCore.pairKey`
        // — the tier-1 keys (sweep sourceDrawerIDs) and tier-2/3 keys
        // (hydrated drawer IDs) must collide regardless of how either surface
        // cased a UUID. This dedup state is built and consumed entirely inside
        // this pass; the hunter's own case-sensitive `settledPairs` set is untouched.
        var livePairs: Set<String> = []
        var withdrawnByPair: [String: [(tier: UInt8?, label: String)]] = [:]
        for tunnel in try await estate.allTunnels() where tunnel.kind == .contradicts {
            guard let s = tunnel.sourceDrawerId, let t = tunnel.targetDrawerId else { continue }
            let pair = TieredContradictionCore.pairKey(s, t)
            switch tunnel.lifecycle {
            case .active, .proposed:
                livePairs.insert(pair)
            case .withdrawn, .superseded:
                if let tier = Self.rejectionTier(ofLabel: tunnel.label) {
                    withdrawnByPair[pair, default: []].append((UInt8(tier), tunnel.label))
                }
            }
        }

        var state = ProposalFilingState(
            livePairs: livePairs, withdrawnByPair: withdrawnByPair, suppressed: 0)

        // ---- Tier 1: the typed proving sweep ----
        var proposed: [String] = []
        var ceilingSkipped = 0
        for finding in sweep.proven {
            let outcome = finding.outcome
            guard outcome.sourceDrawerIDs.count == 2 else { continue }
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the
            // Normal tier (normal + elevated). Restricted/secret rows
            // must not be screened, proposed, or echoed as borderline
            // snippets.
            //
            // Compare the RAW ceiling, never a decoded tier: decoding
            // coerces every unrecognised raw — scale-gapped intermediates
            // and beyond-spec values alike — to `.normal`, so a
            // decode-based check would wave through exactly the rows this
            // gate exists to stop. The sweep already computed this
            // ceiling as the MAX endpoint sensitivity, and it fails
            // closed on an unresolvable endpoint.
            if finding.sensitivityCeilingRaw > AdjectiveSensitivity.elevated.rawValue {
                ceilingSkipped += 1
                continue
            }
            let a = outcome.sourceDrawerIDs[0], b = outcome.sourceDrawerIDs[1]
            let renewalKey = "\(Self.conflictProposalLabelPrefix)\(outcome.ruleID)@\(outcome.ruleVersion)"
            let label = "\(renewalKey) result=\(outcome.resultID)"
            if let id = try await fileProposal(
                handle: handle, estate: estate, state: &state,
                pair: TieredContradictionCore.pairKey(a, b), a: a, b: b,
                tier: 1, renewalKey: renewalKey, label: label, now: now) {
                proposed.append(id)
            }
        }

        // ---- Tiers 2/3: the shared lexical pass ----
        // Same retrieval + cue screen the tiered search reads; the
        // lanes' ranked findings become reviewable proposals, capped by
        // the same 2×/3× fetch budgets the search verb applies.
        var proposedTier2: [String] = []
        var proposedTier3: [String] = []
        let effectiveK = TieredContradictionCore.effectiveTopK(lexicalTopK)
        if effectiveK > 0 {
            let scan = try await lexicalTierScan(
                in: handle, modelID: modelID, probeLimit: probeLimit)
            let tier2Findings = scan.tier2Ranked.prefix(
                TieredContradictionCore.fetchBudget(for: .lexicalStructural, topK: effectiveK))
            let tier3Findings = scan.tier3Ranked.prefix(
                TieredContradictionCore.fetchBudget(for: .lexicalValue, topK: effectiveK))
            // Tier 2 files before tier 3: a pair claimed at tier 2 this
            // pass must not also file at tier 3 (livePairs enforces).
            for finding in tier2Findings {
                let renewalKey =
                    "\(Self.tier2ProposalLabelPrefix)\(finding.cueKind ?? "")@\(Self.conflictCueVersion)"
                if let id = try await fileProposal(
                    handle: handle, estate: estate, state: &state,
                    pair: finding.pairKey,
                    a: finding.drawerA, b: finding.drawerB,
                    tier: 2, renewalKey: renewalKey,
                    label: "\(renewalKey) score=\(finding.score ?? 0)", now: now) {
                    proposedTier2.append(id)
                }
            }
            for finding in tier3Findings {
                let renewalKey =
                    "\(Self.tier3ProposalLabelPrefix)\(finding.cueKind ?? "")@\(Self.conflictCueVersion)"
                if let id = try await fileProposal(
                    handle: handle, estate: estate, state: &state,
                    pair: finding.pairKey,
                    a: finding.drawerA, b: finding.drawerB,
                    tier: 3, renewalKey: renewalKey,
                    label: "\(renewalKey) score=\(finding.score ?? 0)", now: now) {
                    proposedTier3.append(id)
                }
            }
        }

        return ConflictTunnelProposalReport(
            sweep: sweep, proposedTunnelIDs: proposed,
            proposedTier2IDs: proposedTier2, proposedTier3IDs: proposedTier3,
            suppressed: state.suppressed, ceilingSkipped: ceilingSkipped)
    }
}
