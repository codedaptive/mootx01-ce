import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

extension FormalConcepts {

    // Cap on mined concepts fed to the O(N²) cover-delta step. covering() compares
    // every concept pair. Beyond this cap the structural-lens value degrades faster
    // than the CPU cost grows. The cap keeps the moot_lens_concepts path from running
    // an unbounded pair enumeration on a large recall.
    private static let coverDeltaConceptCap: Int = 100

    // Cap on mined concepts fed to ConceptImplications. The engine enumerates
    // pseudo-intents over all supplied concepts, so the cap bounds the enumeration
    // itself, not only the output count.
    private static let implicationConceptCap: Int = 100

    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads
    ) async throws -> Output {
        try verifyCapabilities(required: requiredCapabilities)

        let drawers = try await reads.recall(estate, input.frame, now: input.now)
        let drawerCount = drawers.count

        guard drawerCount > 0 else {
            return Output(concepts: [], drawerCount: 0)
        }

        // 2. Build the FormalContext: one row per drawer. See the FormalConcepts.swift header for the attribute mapping.
        let rows: [[FormalAttribute]] = drawers.map { drawer in
            formalAttributesForDrawer(drawer)
        }
        let context = FormalContext(rows: rows)

        // 3. Mine bounded concepts. The miner's seedMode decides whether seeds are
        // single attributes only (the default) or frequent 2-attribute pairs too.
        let rawConcepts = input.miner.mine(context: context)

        // 4. Relabel row indices to drawer IDs, and attribute triples to "ns.key=value"
        // strings. Stability passes through (nil when stabilityBudget is 0).
        let results: [FormalConceptResult] = rawConcepts.map { concept in
            let intentStrings = concept.intent.map { attr in
                "\(attr.namespace).\(attr.key)=\(attr.value)"
            }
            let extentIDs = concept.extent.map { rowID in
                let idx = Int(rowID)
                return idx < drawers.count ? drawers[idx].id : ""
            }.filter { !$0.isEmpty }
            return FormalConceptResult(
                intent: intentStrings,
                extentDrawerIDs: extentIDs,
                support: concept.support,
                stability: concept.stability)
        }

        // 5. Cover deltas over the mined concept set: a structural lens over the
        // concept order, not a sound implication basis. Empty when fewer than two
        // concepts exist. Capped at coverDeltaConceptCap before covering(), which
        // is O(N²) in concept count.
        let conceptsForCover = Array(rawConcepts.prefix(Self.coverDeltaConceptCap))
        let coverDeltas = ConceptCoverDeltas.covering(concepts: conceptsForCover)

        // 6. Compute the bounded D-G canonical basis over the drawer context. `over:`
        // passes the mined concepts so the engine can reuse their closures. `context:`
        // supplies the closure operator for pseudo-intent enumeration.
        //
        // Cap the concept set at implicationConceptCap. maxImplications limits the
        // output count only, so the cap is what bounds the enumeration over rawConcepts.
        let conceptsForImplications = Array(rawConcepts.prefix(Self.implicationConceptCap))
        let implications = ConceptImplications.conceptImplications(
            over: conceptsForImplications,
            context: context,
            maxImplications: input.maxImplications,
            maxPremiseSize: input.maxPremiseSize
        )

        return Output(
            concepts: results,
            drawerCount: drawerCount,
            coverDeltas: coverDeltas,
            implications: implications
        )
    }
}
