// AriaV2GeniusLocusLensLowerAuthority+PartialCueOutcome.swift — partial-cue matches projected as structured rows.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    func partialCueOutcome(
        _ matches: [CueMatch], frame: RecallFrame, context: AriaV2LensLower.Context
    ) async throws -> AriaV2RecallLensOutcome {
        // Full hydration so drawer.content is populated for bestSpan computation;
        // structured hydration returns content == "" (Swift spec §7.3) which would
        // make every bestSpan nil. Two independent sensitivity axes still gate
        // the row. The adjective ceiling reaches it through the filterChain:
        // BitmapEvaluator injects sensitivityAtMost(.elevated) whenever the
        // chain carries no sensitivity filter of its own, which is a wider
        // condition than an empty chain. The provenance axis is a different bit
        // field and is applied below by AriaV2RecallLensPrivacy.project; neither
        // axis covers the other. This mirrors the keystones path.
        let drawersByID = try await RecipeTools.structuredDrawersByID(
            ids: matches.map(\.id), kit: kit, handle: handle,
            filterChain: frame.filterChain,
            hydrationLevel: .full)
        let nodeNames = try await kit.resolveNodeNames(handle, 
            parentNodeIds: drawersByID.values.map(\.parentNodeId))
        let rows = matches.map { match -> CandidateRowData in
            guard let drawer = drawersByID[match.id] else {
                return .init(id: match.id, eventTime: "-", score: match.score)
            }
            let projection = AriaV2RecallLensPrivacy.project(
                drawer: drawer, subject: drawer.subject,
                bestSpan: drawer.content.isEmpty ? nil : drawer.content,
                sscFacts: drawer.sscFacts, distilled: nil, representation: nil)
            return .init(
                id: drawer.id, subject: projection.subject, bestSpan: projection.bestSpan, sscFacts: projection.sscFacts,
                eventTime: ResultComposer.iso8601(drawer.eventTime), score: match.score,
                room: nodeNames[drawer.parentNodeId]?.room)
        }
        return .init(
            data: ResultComposer.structuredS1(rows: rows, control: .init()),
            compactText: "Found \(rows.count) partial-cue matches.")
    }
}
