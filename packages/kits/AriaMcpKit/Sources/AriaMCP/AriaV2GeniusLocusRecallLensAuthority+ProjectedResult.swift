// AriaV2GeniusLocusRecallLensAuthority+ProjectedResult.swift — the v2 recall projection of typed matches.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

extension AriaV2GeniusLocusRecallLensAuthority {
    /// Project direct lower-kit matches through the full-hydration gate the v2
    /// lens surfaces use.  This function is itself the v2 recall surface for every
    /// recall operation.  It intentionally consumes typed match/drawer
    /// values and never invokes or reparses a v1 tool.
    /// `reportsDistillation` is true only for distilled recall, whose response
    /// always carries `capabilities.distillation`, even with zero rows.
    ///
    /// Full hydration is required so `drawer.content` is populated for
    /// `bestSpan` computation; structured hydration returns `content == ""`
    /// (Swift spec §7.3), which would make `bestSpan` nil for every row.
    func projectedResult(
        _ matches: [ProjectedMatch],
        filterChain: [LocusKit.Filter] = [],
        control: ControlSignals = .init(),
        label: String,
        reportsDistillation: Bool = false,
        verbatimSourceEvidence: Bool = false,
        compressionResults: [CompressionResult] = [],
        echoedQuery: String? = nil
    ) async throws -> AriaV2RecallLensOutcome {
        let shown = Array(matches.prefix(50))
        let drawersByID = try await RecipeTools.structuredDrawersByID(
            ids: shown.map(\.id), kit: kit, handle: handle, filterChain: filterChain,
            hydrationLevel: .full)
        let nodeNames = try await AriaV2RoomNames.resolve(
            kit: kit, handle: handle, parentNodeIds: drawersByID.values.map(\.parentNodeId))
        let rows = shown.map { match -> CandidateRowData in
            guard let drawer = drawersByID[match.id] else {
                return AriaV2RecallLensPrivacy.unavailableRow(
                    id: match.id, eventTime: match.eventTime ?? "-", score: match.score,
                    retrievalSource: match.retrievalSource, tier: match.tier,
                    discardedDistilled: match.distilled, discardedRepresentation: match.representation)
            }
            let projection = AriaV2RecallLensPrivacy.project(
                drawer: drawer, subject: drawer.subject,
                bestSpan: drawer.content.isEmpty ? nil : drawer.content,
                sscFacts: drawer.sscFacts, distilled: match.distilled,
                representation: match.representation)
            return CandidateRowData(
                id: drawer.id, subject: projection.subject, bestSpan: projection.bestSpan, sscFacts: projection.sscFacts,
                eventTime: match.eventTime ?? ResultComposer.iso8601(drawer.eventTime), score: match.score,
                room: nodeNames[drawer.parentNodeId]?.room, retrievalSource: match.retrievalSource,
                distilled: projection.distilled, representation: projection.representation, tier: match.tier,
                spanText: AriaV2SpanText.rowText(drawer: drawer, spanHit: match.spanHit))
        }
        var data = ResultComposer.structuredS1(rows: rows, control: control)
        if verbatimSourceEvidence, var object = data.objectValue {
            // Independent signal reads return source evidence, not the composer's
            // first-sentence preview capped at 120 grapheme clusters (these rows
            // carry no span hit, so no span text). Restore only the
            // body already admitted by AriaV2RecallLensPrivacy above: restricted,
            // secret, unknown-provenance and unavailable rows carry no bestSpan.
            object["results"] = .array(rows.map { row in
                var projected = ResultComposer.structuredRowObject(row).objectValue ?? [:]
                if let body = row.bestSpan { projected["bestSpan"] = .string(body) }
                return .object(projected)
            })
            data = .object(object)
        }
        var compactText = "Returned \(rows.count) \(label) result(s)."
        if let echoedQuery {
            let line = echoedQuery.replacingOccurrences(of: "\r\n", with: " ")
                .replacingOccurrences(of: "\r", with: " ").replacingOccurrences(of: "\n", with: " ")
            compactText += "\nquery: " + line
        }
        if reportsDistillation {
            let savings = distilledSavings(shown: shown, rows: rows)
            data = Self.insertingDistillation(savings, into: data)
            // The display line follows a newline in the compact text.
            compactText += "\n" + savings.display
        }
        if !compressionResults.isEmpty, var object = data.objectValue {
            let visible = Set(rows.filter { $0.distilled != nil }.map(\.id))
            let receipts: [JSONValue] = compressionResults.flatMap { receipt in
                receipt.blocks.filter { visible.contains($0.sourceID) }.map { block in
                    var value: [String: JSONValue] = [
                        "sourceID": .string(block.sourceID), "sourceRevision": .string(block.sourceRevision),
                        "attribution": .string(block.attribution), "status": .string(receipt.status.rawValue),
                        "strategyApplied": .string(receipt.strategyApplied.rawValue),
                        "requestedTokens": .integer(Int64(receipt.requestedTokens)),
                        "actualTokens": .integer(Int64(receipt.actualTokens)),
                        "tokenizerBudgetID": .string(receipt.tokenizerBudgetID),
                        "retainedSpans": .array(block.originalSpans.map { span in .object([
                            "startScalar": .integer(Int64(span.startScalar)), "endScalar": .integer(Int64(span.endScalar)),
                            "startUTF8Byte": .integer(Int64(span.startUTF8Byte)), "endUTF8Byte": .integer(Int64(span.endUTF8Byte))]) })]
                    if let reason = receipt.reason { value["reason"] = .string(reason) }
                    if let provider = receipt.providerIdentity { value["providerIdentity"] = .string(provider) }
                    return .object(value)
                }
            }
            var capabilities = object["capabilities"]?.objectValue ?? [:]
            capabilities["compression"] = .array(receipts)
            object["capabilities"] = .object(capabilities); data = .object(object)
        }
        return .init(data: data, compactText: compactText)
    }
}
