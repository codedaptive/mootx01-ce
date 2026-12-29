// ComposerConformanceTests+VerifyCase.swift: the per-shape dispatch that checks one fixture case against ResultComposer.
// verifyCase is one body kept whole past the 150-line limit: splitting its switch over the fixture shapes would change logic.

import Testing
import Foundation
@testable import AriaMCP

extension ComposerConformanceTests {

    func verifyCase(_ tc: [String: Any]) throws {
        let name = tc["name"] as? String ?? "unknown"
        let shape = tc["shape"] as? String ?? ""

        switch shape {

        // ── S2 listing ────────────────────────────────────────────────────────

        case "s2_listing":
            let wing = tc["wing"] as? String ?? ""
            let room = tc["room"] as? String ?? ""
            let rows = (tc["rows"] as? [[String: Any]] ?? []).map(candidateRow)
            let result = ResultComposer.renderS2Listing(wing: wing, room: room, rows: rows)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S2 listing text mismatch")

        // ── S2 batch get ──────────────────────────────────────────────────────

        case "s2_batch":
            let requestedCount = tc["requestedCount"] as? Int ?? 0
            let rawRows = tc["rows"] as? [[String: Any]] ?? []
            var entries: [ResultComposer.BatchGetEntry] = []
            var resolvedCount = 0
            for rowJSON in rawRows {
                let found = rowJSON["found"] as? Bool ?? false
                if found {
                    entries.append(.found(candidateRow(from: rowJSON)))
                    resolvedCount += 1
                } else {
                    entries.append(.notFound(rowJSON["id"] as? String ?? ""))
                }
            }
            let result = ResultComposer.renderS2BatchGet(
                entries: entries, resolved: resolvedCount, requested: requestedCount)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S2 batch text mismatch")

        // ── S2 empty listing ──────────────────────────────────────────────────

        case "s2_listing_empty":
            let wing = tc["wing"] as? String ?? ""
            let room = tc["room"] as? String ?? ""
            let result = ResultComposer.renderEmptyS2Listing(wing: wing, room: room)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S2 empty listing text mismatch")

        // ── S3 full record ────────────────────────────────────────────────────

        case "s3":
            let rec = tc["record"] as? [String: Any] ?? [:]
            // Tunnels: direction "outgoing"/"incoming" → isOutgoing bool.
            let tunnels = (rec["tunnels"] as? [[String: Any]] ?? []).map { t -> FullRecordTunnel in
                FullRecordTunnel(
                    isOutgoing: (t["direction"] as? String ?? "") == "outgoing",
                    otherID: t["targetID"] as? String ?? "",
                    label: t["label"] as? String ?? ""
                )
            }
            let record = FullRecordData(
                id: rec["id"] as? String ?? "",
                room: rec["room"] as? String ?? "",
                wing: rec["wing"] as? String ?? "",
                subject: rec["subject"] as? String,
                filedAt: rec["filedAt"] as? String ?? "",
                eventTime: rec["eventTime"] as? String ?? "",
                state: rec["state"] as? String ?? "",
                trust: rec["trust"] as? String ?? "",
                sensitivity: rec["sensitivity"] as? String ?? "",
                exportability: rec["exportability"] as? String ?? "",
                confirmation: rec["confirmation"] as? String ?? "",
                lineageID: rec["lineageID"] as? String ?? "",
                tunnels: tunnels,
                content: rec["content"] as? String ?? ""
            )
            let result = ResultComposer.renderS3Record(record)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S3 text mismatch")

        // ── S4 fact search ────────────────────────────────────────────────────

        case "s4_search":
            let facts = (tc["facts"] as? [[String: Any]] ?? []).map { f -> FactSearchRow in
                FactSearchRow(
                    factID: f["factID"] as? String ?? "",
                    subject: f["subject"] as? String ?? "",
                    predicate: f["predicate"] as? String ?? "",
                    object: f["object"] as? String ?? "",
                    sourceDrawerID: f["sourceDrawerID"] as? String,
                    filedAt: f["filedAt"] as? String ?? ""
                )
            }
            let result = ResultComposer.renderS4FactSearch(facts: facts)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S4 search text mismatch")

        // ── S4 fact timeline ──────────────────────────────────────────────────

        case "s4_timeline":
            let facts = (tc["facts"] as? [[String: Any]] ?? []).map { f -> FactTimelineRow in
                FactTimelineRow(
                    filedAt: f["filedAt"] as? String ?? "",
                    lifecycle: f["lifecycle"] as? String ?? "",
                    factID: f["factID"] as? String ?? "",
                    subject: f["subject"] as? String ?? "",
                    predicate: f["predicate"] as? String ?? "",
                    object: f["object"] as? String ?? "",
                    sourceDrawerID: f["sourceDrawerID"] as? String
                )
            }
            let result = ResultComposer.renderS4FactTimeline(facts: facts)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S4 timeline text mismatch")

        // ── S5 edge rows ──────────────────────────────────────────────────────

        case "s5":
            let direction = tc["direction"] as? String ?? "outgoing"
            let edges = (tc["edges"] as? [[String: Any]] ?? []).map { e -> EdgeRow in
                let far = candidateRow(from: e["farEndpoint"] as? [String: Any] ?? [:])
                return EdgeRow(
                    tunnelID: e["tunnelID"] as? String ?? "",
                    kindLabel: e["kindLabel"] as? String ?? "",
                    lifecycle: e["lifecycle"] as? String,
                    farEndpoint: far
                )
            }
            let result = ResultComposer.renderS5Edges(direction: direction, edges: edges)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S5 text mismatch")

        // ── S6 tabular query ──────────────────────────────────────────────────

        case "s6_query":
            // Decode S6 rows: JSON value types map to TabularCellValue.
            // NULL maps to nil; integer JSON numbers → .integer; float → .float;
            // bool → .bool; string → .text.
            let rawRows = tc["rows"] as? [[Any?]] ?? []
            let columns = tc["columns"] as? [String] ?? []
            let typedRows: [[TabularCellValue?]] = rawRows.map { rawRow in
                rawRow.map { cell -> TabularCellValue? in
                    guard let cell = cell else { return nil }
                    if cell is NSNull { return nil }
                    if let n = cell as? NSNumber {
                        if CFGetTypeID(n) == CFBooleanGetTypeID() {
                            return .bool(n.boolValue)
                        }
                        // Determine integer vs float from NSNumber's type code.
                        let typeCode = String(cString: n.objCType)
                        if typeCode == "d" || typeCode == "f" {
                            return .float(n.doubleValue)
                        }
                        return .integer(n.int64Value)
                    }
                    if let s = cell as? String { return .text(s) }
                    return nil
                }
            }
            let data = TabularQueryData(
                datasetID: tc["datasetID"] as? String ?? "",
                datasetName: tc["datasetName"] as? String ?? "",
                returned: tc["returned"] as? Int ?? 0,
                total: tc["total"] as? Int,
                limit: tc["limit"] as? Int ?? 0,
                orderColumn: tc["orderCol"] as? String ?? "",
                orderDirection: tc["orderDir"] as? String ?? "",
                columns: columns,
                rows: typedRows
            )
            let result = ResultComposer.renderS6Query(data)
            let expectedText = tc["expectedText"] as? String ?? ""
            // UTF-8 bytes, not String ==: Swift's String equality is canonical
            // equivalence, which would accept a different spelling of the same
            // text. Rust compares bytes, so this pins both ports to the bytes.
            #expect(Array(result.text.utf8) == Array(expectedText.utf8),
                    "[\(name)] S6 query text mismatch")

        // ── S6 dataset stats ──────────────────────────────────────────────────

        case "s6_stats":
            let colStats = (tc["columns"] as? [[String: Any]] ?? []).map { c -> TabularColumnStats in
                TabularColumnStats(
                    name: c["name"] as? String ?? "",
                    count: c["count"] as? Int ?? 0,
                    nulls: c["nulls"] as? Int ?? 0,
                    distinct: c["distinct"] as? Int ?? 0,
                    min: c["min"] as? String,
                    max: c["max"] as? String,
                    mean: c["mean"] as? String,
                    stddev: c["stddev"] as? String
                )
            }
            let data = TabularStatsData(
                datasetID: tc["datasetID"] as? String ?? "",
                datasetName: tc["datasetName"] as? String ?? "",
                totalRows: tc["totalRows"] as? Int ?? 0,
                totalColumns: tc["totalCols"] as? Int ?? 0,
                columns: colStats
            )
            let result = ResultComposer.renderS6Stats(data)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] S6 stats text mismatch")

        // ── Grounded synthesis ────────────────────────────────────────────────

        case "synthesis", "synthesis_whole_estate":
            let rows = (tc["rows"] as? [[String: Any]] ?? []).map(candidateRow)
            let control = controlSignals(from: tc["control"] as? [String: Any] ?? [:])
            let cueTerms = tc["cueTerms"] as? [String]
            let summaryText = tc["summary"] as? String ?? ""
            let data = SynthesisData(
                drawerCount: tc["drawerCount"] as? Int ?? 0,
                cueTerms: cueTerms,
                summary: summaryText,
                rows: rows,
                control: control
            )
            let result = ResultComposer.renderSynthesis(data)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] synthesis text mismatch")
            // Verify cues + summary keys in the structured output.
            if let topLevel = tc["expectedStructuredTopLevel"] as? [String: Any] {
                guard case .object(let obj) = result.structured else {
                    Issue.record("[\(name)] synthesis structured must be an object")
                    return
                }
                if let expCues = topLevel["cues"] as? [String] {
                    #expect(obj["cues"] == .array(expCues.map { .string($0) }),
                            "[\(name)] synthesis cues mismatch")
                }
                if let expSummary = topLevel["summary"] as? String {
                    #expect(obj["summary"] == .string(expSummary),
                            "[\(name)] synthesis summary mismatch")
                }
            }

        // ── Vague recall ──────────────────────────────────────────────────────

        case "vague":
            let summaries = (tc["summaries"] as? [[String: Any]] ?? []).map(candidateRow)
            let originals = (tc["originals"] as? [[String: Any]] ?? []).map(candidateRow)
            let control = controlSignals(from: tc["control"] as? [String: Any] ?? [:])
            let result = ResultComposer.renderVagueRecall(
                summaries: summaries, originals: originals, control: control)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] vague recall text mismatch")

        // ── Distilled recall ──────────────────────────────────────────────────

        case "distilled":
            let rows = (tc["rows"] as? [[String: Any]] ?? []).map(candidateRow)
            let control = controlSignals(from: tc["control"] as? [String: Any] ?? [:])
            let result = ResultComposer.renderDistilledRecall(rows: rows, control: control)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] distilled recall text mismatch")

        // ── Federated recall ──────────────────────────────────────────────────

        case "federated":
            let sections = (tc["estates"] as? [[String: Any]] ?? []).map { e -> FederatedSection in
                let rows = (e["rows"] as? [[String: Any]] ?? []).map(candidateRow)
                let control = controlSignals(from: e["control"] as? [String: Any] ?? [:])
                return FederatedSection(
                    estateName: e["estateName"] as? String ?? "",
                    estateID: e["estateID"] as? String ?? "",
                    rows: rows,
                    control: control
                )
            }
            let result = ResultComposer.renderFederatedRecall(estates: sections)
            let expectedText = tc["expectedText"] as? String ?? ""
            #expect(result.text == expectedText,
                    "[\(name)] federated recall text mismatch")

        default:
            // Unknown shape: fail explicitly so the fixture and the test stay in sync.
            Issue.record("[\(name)] unknown fixture shape: \(shape)")
        }
    }
}
