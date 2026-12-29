import Foundation
import AriaMCPWire

extension ReviewLineParsing {

    // MARK: fact_search

    /// Active KG facts, dated by event_time. source_filed_at describes the
    /// source memory, not the fact, and must not drive the review window.
    static func facts(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "facts").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let id = object["fact_id"]?.stringValue, !id.isEmpty,
                  let subject = object["subject"]?.stringValue,
                  let predicate = object["predicate"]?.stringValue,
                  let value = object["object"]?.stringValue,
                  let stamp = object["event_time"]?.stringValue,
                  let occurredAt = instant(stamp) else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: id, ordinal: ordinal),
                title: subject,
                detail: "\(predicate) \(value)",
                subjectID: id,
                occurredAt: occurredAt,
                provenance: context.provenance(
                    line: "structured row: data.facts[\(ordinal)] fact_id=\(id) event_time=\(stamp)"))
        }
    }

    // MARK: read_journal

    /// The producer has no agent argument. Apply that optional selection to
    /// agent_name here, before the builder's independent window keep filter.
    static func journal(
        _ response: ReviewToolResponse, _ context: ReviewProvenanceContext, agent: String? = nil
    ) -> [ReviewItem] {
        rows(response, key: "entries").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let agentName = object["agent_name"]?.stringValue,
                  agent == nil || agentName == agent,
                  let entry = object["entry"]?.stringValue,
                  let stamp = object["written_at"]?.stringValue,
                  let occurredAt = instant(stamp) else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: nil, ordinal: ordinal),
                title: stamp,
                detail: entry,
                occurredAt: occurredAt,
                provenance: context.provenance(
                    line: "structured row: data.entries[\(ordinal)] agent_name=\(agentName) written_at=\(stamp) entry=\(entry)"))
        }
    }

    // MARK: memory_search

    /// Search rows carry memory_id, subject and/or excerpt. The absence marker
    /// gates a row even when it also has an excerpt; no display text is decoded.
    static func drawers(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "results").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let id = object["memory_id"]?.stringValue, !id.isEmpty else { return nil }
            let subject = object["subject"]?.stringValue
            let excerpt = object["excerpt"]?.stringValue
            guard subject != ARIAServerConstants.noSubjectMarker,
                  let detail = excerpt ?? subject else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: id, ordinal: ordinal),
                title: subject ?? id,
                detail: detail,
                subjectID: id,
                provenance: context.provenance(
                    line: "structured row: data.results[\(ordinal)] memory_id=\(id) excerpt=\(detail)"))
        }
    }
}
