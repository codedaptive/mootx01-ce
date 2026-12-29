// The v2 memory operation `moot_memory_search` and its compact row.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

extension AriaV2MemoryOperations {
    public func search(arguments: JSONValue) async throws -> JSONValue {
        try await search(AriaV2MemorySearchRequest(arguments: arguments))
    }

    public func search(_ request: AriaV2MemorySearchRequest) async throws -> JSONValue {
        let result: AriaV2SearchResult
        do {
            result = try await backend.search(request, context: context)
        } catch let failure as AriaV2MemoryPlacementUnavailable {
            // Search keeps its own failure path: the storage error reaches the
            // dispatcher as it is, never the placement refusal.
            throw failure.underlying
        }
        // Lower recall may return a broader candidate pool than the public
        // request limit. Authorization happens first, then the selected v2
        // boundary enforces the caller-visible ceiling.
        let visible = Array(result.records.lazy.filter { $0.record.isAuthorized }.prefix(request.limit))
        await context.usageLedger.recordSurfaced(visible.map { $0.record.memoryID }, estateID: context.estateID, callerID: context.callerID, at: context.now())

        // Build the data object. The answer block is included in `data` when present,
        // as a typed structured object (not text lines) per the v2 response contract.
        var dataFields: [String: JSONValue] = [
            "results": .array(visible.map { Self.compact($0.record, score: $0.score, query: request.query) }),
        ]
        if let block = result.answerBlock {
            // citationIDs are RowID (String) storage identifiers. Canonicalize
            // to lowercase UUID format matching the v2 memory_id convention.
            let canonicalCitations = block.citationIDs.compactMap { rowID -> String? in
                UUID(uuidString: rowID).map { AriaV2ArgumentDecoder.canonicalUUID($0) } ?? rowID.lowercased()
            }
            dataFields["answer"] = .object([
                "text": .string(block.text),
                "confidence": .string(block.confidence.rawValue),
                "citations": .array(canonicalCitations.map { .string($0) }),
                "signals": .object([
                    "margin": .double(block.signals.margin),
                    "lane_agreement": .double(block.signals.laneAgreement),
                    "dense_spread": .double(block.signals.denseSpread),
                    "containment": .bool(block.signals.containment),
                ]),
            ])
        }

        // Build compact text. For answer:never, "found N candidate memory(ies)".
        // For answer:always|auto when an answer block is present, prepend the
        // answer block header lines before the found-N row. The compact text is
        // clamped to 512 Unicode scalars by the envelope.
        let countWord = result.totalCount == 1 ? "memory" : "memories"
        let foundHeader = "found \(result.totalCount) candidate \(countWord)"
        var compactText: String
        if let block = result.answerBlock {
            var headerLines = [
                "answer: \(block.text)",
                "confidence: \(block.confidence.rawValue)",
            ]
            if !block.citationIDs.isEmpty {
                // citationIDs are RowID (String); canonicalize to lowercase UUID format.
                let citStr = block.citationIDs.prefix(5).map { rowID -> String in
                    UUID(uuidString: rowID).map { AriaV2ArgumentDecoder.canonicalUUID($0) } ?? rowID.lowercased()
                }.joined(separator: ", ")
                headerLines.append("citations: \(citStr)")
            }
            headerLines.append(
                "signals: margin=\(block.signals.margin) "
                + "lane_agreement=\(block.signals.laneAgreement) "
                + "dense_spread=\(block.signals.denseSpread) "
                + "containment=\(block.signals.containment)"
            )
            compactText = headerLines.joined(separator: "\n") + "\n" + foundHeader
        } else {
            compactText = foundHeader
        }
        // explain: append discrimination line when requested and the signal warrants it.
        // Control line order: discrimination precedes degradation (ResultComposer.controlLines
        // §1 before §3). Only low and medium are surfaced in v2 compact text
        // (high/single/not_found are silent).
        if request.explain {
            let scores = visible.map { $0.score }
            var discrimination = RecallDiscrimination.classify(scores)
            // A lexical-only ranking cannot support a high verdict.
            if !result.spanRerankRegistered, discrimination == .high {
                discrimination = .medium
            }
            switch discrimination {
            case .low, .medium:
                compactText += "\n" + RecallDiscrimination.resultLine(for: discrimination)
            default:
                break
            }
        }
        // Degradation: append control line AFTER discrimination
        // (ResultComposer.controlLines §3 follows §1). rrf on unionBest mode
        // records "unionBest.rrf" in degradedStages; matrixAware runs cleanly with no
        // degradation — the difference discriminates door=rrf from door=matrixAware in
        // the DoorDispatchTests discriminating assertion.
        if !result.degradedStages.isEmpty {
            compactText += "\n" + ResultComposer.degradedLine(result.degradedStages)
        }

        return AriaV2Envelope.success(
            tool: "moot_memory_search",
            effect: .read,
            data: .object(dataFields),
            meta: Self.meta(),
            compactText: compactText
        )
    }

    /// One search row. The excerpt is the passage that matched `query`
    /// (`AriaV2Envelope.matchingExcerpt`), a breadcrumb into the memory; the
    /// rank is the computed match.
    private static func compact(_ record: AriaV2MemoryRecord, score: Double, query: String?) -> JSONValue {
        var result: [String: JSONValue] = ["memory_id": .string(id(record.memoryID)), "score": .double(score), "fetch": fetch(record.memoryID)]
        // Every row the AI picks from carries when its event happened: time
        // is data on the row, never a weight in the engine.
        result["event_time"] = .string(iso8601(record.eventTime))
        if let subject = record.subject { result["subject"] = .string(AriaV2Envelope.compactText(subject)) }
        if let provenance = record.provenance { result["provenance"] = .string(provenance) }
        if let context = record.context { result["context"] = .string(AriaV2Envelope.compactText(context)) }
        if !record.content.isEmpty { result["excerpt"] = .string(AriaV2Envelope.matchingExcerpt(record.content, query: query)) }
        return .object(result)
    }
}
