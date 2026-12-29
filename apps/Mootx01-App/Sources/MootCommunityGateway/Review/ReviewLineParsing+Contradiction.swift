import Foundation
import AriaMCPWire

extension ReviewLineParsing {

    // MARK: contradiction — tunnels

    /// Only the explicit proposed lifecycle marks open work. Endpoint ids are
    /// optional on the wire; an omitted endpoint is left unnamed, not invented.
    static func contradictionTunnels(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "contradictsTunnels").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let id = object["id"]?.stringValue, !id.isEmpty,
                  let lifecycle = object["lifecycle"]?.stringValue else { return nil }
            let source = object["sourceDrawerId"]?.stringValue
            let target = object["targetDrawerId"]?.stringValue
            let endpoints = [source, target].compactMap { $0 }
            let title = endpoints.isEmpty ? id : endpoints.joined(separator: " contradicts ")
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: id, ordinal: ordinal),
                title: title,
                detail: title,
                subjectID: id,
                status: lifecycle == "proposed" ? .proposed : .recorded,
                provenance: context.provenance(
                    line: "structured row: data.contradictsTunnels[\(ordinal)] id=\(id) lifecycle=\(lifecycle)"))
        }
    }

    // MARK: contradiction — conflicting facts

    /// A lens group has no fact ids. Its wire ordinal keeps fallback provenance
    /// tied to the original group while the builder resolves authorized fact rows.
    struct ConflictingFactGroup: Sendable, Equatable {
        let ordinal: Int
        let subject: String
        let predicate: String
        let objects: [String]
    }

    /// Preserve the lens's group order and its ceiling of 20 groups, bounding the
    /// builder's sequential fact-search follow-ups even for a malformed response.
    static func conflictingFactGroups(_ response: ReviewToolResponse) -> [ConflictingFactGroup] {
        rows(response, key: "conflictingFacts").prefix(20).enumerated().compactMap { ordinal, row in
            guard let group = row.objectValue,
                  let subject = group["subject"]?.stringValue, !subject.isEmpty,
                  let predicate = group["predicate"]?.stringValue, !predicate.isEmpty,
                  let objects = group["objects"]?.arrayValue else { return nil }
            return ConflictingFactGroup(
                ordinal: ordinal, subject: subject, predicate: predicate,
                objects: objects.compactMap(\.stringValue))
        }
    }

    /// Keep every fact row whose subject, predicate and object match the lens
    /// group case-insensitively. Search is broader than group membership, so none
    /// of the three comparisons can be omitted. A missing match or refused search
    /// leaves that object's lens item id-less, never a fabricated mutation target.
    static func conflictingFacts(
        _ group: ConflictingFactGroup,
        _ context: ReviewProvenanceContext,
        facts response: ReviewToolResponse,
        factContext: ReviewProvenanceContext,
        itemOffset: Int
    ) -> [ReviewItem] {
        let objects = Set(group.objects.map { $0.lowercased() })
        var resolvedObjects = Set<String>()
        var items: [ReviewItem] = []
        if !response.isError {
            for (ordinal, row) in rows(response, key: "facts").enumerated() {
                guard let fact = row.objectValue,
                      let id = fact["fact_id"]?.stringValue, !id.isEmpty,
                      let subject = fact["subject"]?.stringValue,
                      subject.lowercased() == group.subject.lowercased(),
                      let predicate = fact["predicate"]?.stringValue,
                      predicate.lowercased() == group.predicate.lowercased(),
                      let object = fact["object"]?.stringValue,
                      objects.contains(object.lowercased()),
                      let stamp = fact["event_time"]?.stringValue,
                      let occurredAt = instant(stamp) else { continue }
                resolvedObjects.insert(object.lowercased())
                items.append(ReviewItem(
                    id: ReviewItem.makeID(surface: factContext.surface, subjectID: id, ordinal: ordinal),
                    title: "[\(subject)] \(predicate)", detail: object,
                    subjectID: id, occurredAt: occurredAt,
                    provenance: factContext.provenance(
                        line: "structured row: data.facts[\(ordinal)] fact_id=\(id) event_time=\(stamp)")))
            }
        }
        // Resolved rows retain producer order; unresolved objects follow in lens
        // order. Ordinal ids are report-local, while resolved ids name real rows.
        for object in group.objects where !resolvedObjects.contains(object.lowercased()) {
            items.append(ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: nil, ordinal: itemOffset + items.count),
                title: "[\(group.subject)] \(group.predicate)", detail: object,
                provenance: context.provenance(
                    line: "structured row: data.conflictingFacts[\(group.ordinal)] subject=\(group.subject) predicate=\(group.predicate) object=\(object)")))
        }
        return items
    }
}
