import Foundation
import LocusKit
import SubstrateML

internal extension GeniusLocusKit {

    /// Run the shared lexical retrieval pass and classify candidates
    /// into tier-2/3 findings. Same retrieval the hunter runs (probe
    /// sampling + kNN lane + BM25 corpus lane), executed ONCE — both
    /// lexical tiers classify out of this single candidate set.
    /// Proximity uses the hunter's same 64 default (the cue screen is
    /// the precision gate; proximity only bounds the candidate set).
    func lexicalTierScan(
        in handle: EstateHandle,
        modelID: String,
        probeLimit: Int
    ) async throws -> LexicalLaneScan {
        let candidates = try await contradictionCandidatePairs(
            in: handle, modelID: modelID, probeLimit: probeLimit,
            proximityThreshold: 64)

        // Batched late hydration through the hunter's same gated seam:
        // load every candidate body once.
        let estate = try estate(for: handle)
        let allIDs = Array(Set(candidates.pairs.flatMap { [$0.a, $0.b] }))
        var drawersByID: [String: Drawer] = [:]
        if !allIDs.isEmpty {
            for drawer in try await estate.hydrateBodies(ids: allIDs) {
                drawersByID[drawer.id] = drawer
            }
        }

        var tier2: [TierFinding] = []
        var tier3: [TierFinding] = []
        for pair in candidates.pairs {
            guard let a = drawersByID[pair.a], let b = drawersByID[pair.b],
                  a.tombstonedAt == nil, b.tombstonedAt == nil else { continue }
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            guard a.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue,
                  b.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue
            else { continue }

            let cue = ConflictCue.evaluate(a.content, b.content)
            // Cue classifier: structural cues → tier 2, value
            // divergence → tier 3, none → nil. The lexical screen never
            // yields tier 1 (proof is the typed lane's job), so an
            // unexpected mapping is dropped rather than misfiled.
            guard let cueTier = cue.kind.contradictionTier,
                  let tierClass = ContradictionTier(rawValue: cueTier),
                  tierClass != .typedProven else { continue }

            let ordered = TieredContradictionCore.orderedPair(a.id, b.id)
            let first = drawersByID[ordered.a] ?? a
            let second = drawersByID[ordered.b] ?? b
            let finding = TierFinding(
                tier: tierClass,
                pairKey: TieredContradictionCore.pairKey(a.id, b.id),
                drawerA: ordered.a,
                drawerB: ordered.b,
                cueKind: cue.kind.rawValue,
                ruleID: nil,
                ruleVersion: nil,
                score: cue.score,
                sourceSnippet: String(first.content.prefix(Self.huntSnippetLimit)),
                targetSnippet: String(second.content.prefix(Self.huntSnippetLimit)),
                resultID: nil,
                coordinateDigest: nil,
                sensitivityCeilingRaw: nil)
            switch tierClass {
            case .lexicalStructural: tier2.append(finding)
            case .lexicalValue: tier3.append(finding)
            case .typedProven: break // unreachable per the guard above
            }
        }
        return LexicalLaneScan(
            vectorStoreAvailable: candidates.vectorStoreAvailable,
            probesScanned: candidates.probeIDs.count,
            tier2Candidates: tier2.count,
            tier3Candidates: tier3.count,
            tier2Ranked: TieredContradictionCore.rankLexical(tier2),
            tier3Ranked: TieredContradictionCore.rankLexical(tier3))
    }
}
