import AriaMCPWire
import Foundation
import LocusKit
import ServingLib

/// The JSON projections of the family's typed results and the v2 envelope helpers.
extension AriaV2KnowledgeJournalService {
    static func factQueryPage(_ page: FactQueryPage) -> JSONValue {
        func json<T: Encodable>(_ value: T) -> JSONValue {
            let encoder = JSONEncoder()
            encoder.dateEncodingStrategy = .iso8601
            guard let data = try? encoder.encode(value), let result = try? JSONValue.from(JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])) else {
                return .null
            }
            return result
        }
        let rows: [JSONValue] = page.facts.map { record in
            let fact = record.fact
            var row: [String: JSONValue] = [
                "fact_id": .string(UUID(uuidString: fact.id).map(id) ?? fact.id),
                "subject": .string(fact.subject), "predicate": .string(fact.predicate), "object": .string(fact.object),
                "source_memory_id": .string(UUID(uuidString: fact.sourceDrawerID).map(id) ?? fact.sourceDrawerID),
                "event_time": .string(iso8601(fact.filedAt)), "state": .string(String(describing: fact.state)),
                "evidence_quote": .string(fact.evidenceQuote),
                // Always emitted (contract 2.0.0 C17): the review UI lists provisional facts.
                "provisional": .bool(fact.isProvisional),
            ]
            row["canonicalValue"] = json(record.canonicalValue)
            row["sourceContext"] = .object([
                "sourceID": .string(UUID(uuidString: record.source.sourceID).map(id) ?? record.source.sourceID),
                "sourceRevision": .string(record.source.sourceRevision),
                "currentState": .string(record.source.currentState.rawValue),
                "visibleSuccessorIDs": .array(record.source.visibleSuccessorIDs.map { .string(UUID(uuidString: $0).map(id) ?? $0) }),
                "sourceTimestamp": .string(iso8601(record.source.sourceTimestamp)),
                "evidenceAvailable": .bool(record.source.evidenceAvailable),
            ])
            row["evidence"] = .object([
                "quote": .string(record.fact.evidenceQuote),
                "startUTF8Byte": .integer(Int64(record.fact.evidenceStartUTF8Byte)),
                "endUTF8Byte": .integer(Int64(record.fact.evidenceEndUTF8Byte)),
            ])
            return .object(row)
        }
        return .object([
            "facts": .array(rows),
            "nextCursor": page.nextCursor.map(JSONValue.string) ?? .null,
            "enumerationComplete": .bool(page.enumerationComplete),
            "coverage": json(page.coverage),
            "snapshotRevision": .string(page.snapshotRevision),
        ])
    }

    static func success(_ operation: AriaV2KnowledgeJournalOperation, effect: AriaV2OperationEffect, data: JSONValue, text: String) -> JSONValue {
        AriaV2Envelope.success(tool: operation.rawValue, effect: effect, data: data, meta: ["completeness": .string("incomplete")], compactText: text)
    }

    static func refusal(_ operation: AriaV2KnowledgeJournalOperation, _ error: AriaV2OperationalRefusal) -> JSONValue {
        AriaV2Envelope.refusal(tool: operation.rawValue, error: error)
    }

    static func tunnel(_ tunnel: AriaV2KnowledgeTunnel) -> JSONValue {
        var value: [String: JSONValue] = [
            "tunnel_id": .string(id(tunnel.tunnelID)), "kind": .string(tunnel.kind),
            // Always emitted: a caller that cannot see the lifecycle cannot
            // tell a confirmed link from an unreviewed machine proposal.
            "lifecycle": .string(tunnel.lifecycle),
        ]
        if let fromID = tunnel.fromID { value["from_id"] = .string(id(fromID)) }
        if let toID = tunnel.toID { value["to_id"] = .string(id(toID)) }
        return .object(value)
    }

    static func fact(_ fact: AriaV2KnowledgeFact) -> JSONValue {
        var value: [String: JSONValue] = [
            "fact_id": .string(id(fact.factID)), "subject": .string(fact.subject), "predicate": .string(fact.predicate),
            "object": .string(fact.object), "event_time": .string(iso8601(fact.eventTime)), "state": .string(fact.state),
            // Always emitted (contract 2.0.0 C17): a caller that cannot see it cannot tell an
            // accepted fact from one awaiting review.
            "provisional": .bool(fact.provisional),
        ]
        if let sourceMemoryID = fact.sourceMemoryID {
            value["source_memory_id"] = .string(id(sourceMemoryID))
        }
        if let state = fact.sourceState { value["source_state"] = .string(state) }
        if let date = fact.sourceFiledAt { value["source_filed_at"] = .string(iso8601(date)) }
        if let date = fact.sourceEventTime { value["source_event_time"] = .string(iso8601(date)) }
        if let successors = fact.sourceSupersededBy {
            value["source_superseded_by"] = .array(successors.map { .string(id($0)) })
        }
        if let evidence = fact.evidenceQuote { value["evidence_quote"] = .string(evidence) }
        if let canonical = fact.canonicalValue,
           let data = try? JSONEncoder().encode(canonical),
           let object = try? JSONSerialization.jsonObject(with: data),
           let encoded = try? JSONValue.from(object) { value["canonical_value"] = encoded }

        return .object(value)
    }

    static func journal(_ entry: AriaV2KnowledgeJournalEntry) -> JSONValue {
        .object(["agent_name": .string(entry.agentName), "entry": .string(entry.entry), "written_at": .string(iso8601(entry.writtenAt))])
    }

    static func id(_ id: UUID) -> String { AriaV2ArgumentDecoder.canonicalUUID(id) }
    static func iso8601(_ date: Date) -> String { ISO8601DateFormatter().string(from: date) }
}
