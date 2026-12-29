// AriaV2GeniusLocusOrchestrationProvider+Synthesize.swift — grounded synthesis over the selected estate.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusOrchestrationProvider {
    public func synthesize(
        _ request: AriaV2SynthesizeRequest,
        context: AriaV2OrchestrationContext
    ) async throws -> AriaV2SynthesisData {
        try requireSelectedEstate(context)
        var frame = try recallFrame(
            filter: request.filter,
            limit: request.limit,
            ordering: nil,
            hydrationLevel: .full
        )
        // Wing scope composes with the filter exactly as the recall
        // operations compose theirs (AriaV2GeniusLocusRecallLensAuthority.execute: `.all([f, .inWing])`):
        // the chain is AND-evaluated, so the wing narrows the candidate pool.
        if let wing = request.wing {
            frame.filterChain.append(.inWing(wing))
        }
        let output = try await GroundedSynthesis().run(
            input: .init(
                frame: frame,
                now: context.now(),
                cueTerms: try Self.groundedCueTerms(request.query),
                cap: request.limit,
                query: request.query,
                // ARIA's public read surface must not feed provenance-sensitive
                // content into an ephemeral synthesis result.
                excludeProvenanceSensitive: true,
                scoredLaneScoring: .matrixAware
            ),
            estate: handle,
            kit: kit
        )
        let loaded = try await kit.getDrawers(in: handle, 
            ids: output.rankedIDs, hydrationLevel: .full)
        // Grouped by LocusID.key, which one UUID has in every spelling; a ranked
        // id that names two stored rows is refused.
        let grouped = Dictionary(grouping: loaded, by: { LocusID.key($0.id) })
        let memories = try output.rankedIDs.map { id -> AriaV2CompactMemory in
            guard let memoryID = UUID(uuidString: id),
                  let matches = grouped[LocusID.key(id)], matches.count == 1,
                  let drawer = matches.first,
                  [.normal, .elevated].contains(Sensitivity.failClosed(provenance: drawer.provenance))
            else { throw AriaV2OrchestrationLowerError.invalidLowerIdentity(id) }
            return .init(
                memoryID: memoryID,
                // 512-scalar compact form is the frozen v2 contract.
                subject: drawer.subject.map { AriaV2Envelope.compactText($0) },
                provenance: String(describing: drawer.sourceType).lowercased(),
                // context carries the drawer's subject so every compact row exposes the
                // one-sentence assertion the user filed, matching the search-path shape.
                context: drawer.subject.map { AriaV2Envelope.compactText($0) },
                excerpt: drawer.content)
        }
        return .init(
            summary: output.context.summary,
            cues: output.context.patterns,
            results: memories
        )
    }
}
