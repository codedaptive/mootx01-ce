import Foundation
import GeniusLocusKit
import LocusKit

/// Fact search, canonical fact queries and the fact timeline.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    public func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] {
        try await factSearch(request, context: context, sourceIDExact: nil, subjectExact: nil)
    }

    public func factSearch(
        _ request: AriaV2FactSearchRequest,
        context: AriaV2MemoryOperationContext,
        sourceIDExact: String?,
        subjectExact: String?
    ) async throws -> [AriaV2KnowledgeFact] {
        try validateEstate(request.estateID, context: context)
        let facts: [KGFact]
        if sourceIDExact != nil || subjectExact != nil {
            facts = try await kit.kgFacts(in: handle, 
                subjectEq: subjectExact,
                sourceDrawerIDEq: sourceIDExact)
        } else {
            facts = try await kit.recallKGFacts(handle)
        }
        // The call's start_date / end_date window over the
        // fact's event time, which is its filedAt: moot_file_fact's event_time
        // lands there and the row's event_time reads from it.
        let window = try await AriaV2EventWindow.window()
        let matching = facts.filter { fact in
                (window?.contains(fact.filedAt) ?? true) &&
                // The provider's source/subject selectors are its own stable
                // 1.1 contract. Keep the SQL equality predicates above for
                // normal stores, then enforce both exact values again at this
                // boundary so a storage implementation cannot broaden a
                // first-party inventory. The selected public v2 grammar never
                // supplies either selector (both are nil there).
                (sourceIDExact == nil || fact.sourceDrawerID == sourceIDExact)
                    && (subjectExact == nil || fact.subject == subjectExact)
                    && Self.matches(fact, query: request.query, subject: request.subject, predicate: request.predicate, object: request.object)
                    && (request.reviewState?.contains(fact) ?? true)
            }
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        return try await factProjections(matching, context: context, limit: request.limit, gate: &gate)
    }

    public func canonicalFactQuery(_ requested: FactQuery, context: AriaV2MemoryOperationContext,
                                   requestedSourceIDs: [String]?, sourceIDExact: String?,
                                   subjectExact: String?) async throws -> FactQueryPage? {
        try validateEstate(nil, context: context)
        let drawers = try await kit.allDrawers(in: handle)
        let authorizedDrawers = drawers.filter { drawer in
            drawer.tombstonedAt == nil && drawer.state != .tombstoned && drawer.state != .rejected
                && drawer.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue
                && (!context.exportableOnly || drawer.exportability == .public_)
        }
        let authorized = authorizedDrawers.map(\.id)
        let allows: (String) -> Bool = { candidate in
            let key = LocusID.key(candidate)
            return authorized.contains(where: { LocusID.key($0) == key })
                && (requestedSourceIDs == nil || requestedSourceIDs!.contains(where: { LocusID.key($0) == key }))
                && (sourceIDExact == nil || LocusID.key(sourceIDExact!) == key)
        }
        let sourceIDs = authorized.filter(allows).sorted()
        let subject: String?
        if let subjectExact, let requestedSubject = requested.subject, subjectExact != requestedSubject {
            subject = "\u{0}"
        } else { subject = subjectExact ?? requested.subject }
        // Under a live grant a fact whose restricted or secret source fails
        // its read-under-grant audit is not served; the query reruns with
        // that source out of scope, so the page refills.
        let scoped = Set(sourceIDs)
        return try await admittedCanonicalPage(
            sources: authorizedDrawers.filter { scoped.contains($0.id) }.sorted { $0.id < $1.id }, context: context
        ) { scope in
            try await kit.queryFacts(FactQuery(catalogID: requested.catalogID, shapeID: requested.shapeID,
                predicateIDs: requested.predicateIDs, subject: subject, scope: .sourceIDs(scope),
                sourceStates: requested.sourceStates, assertionKinds: requested.assertionKinds,
                polarities: requested.polarities, modalities: requested.modalities,
                limit: requested.limit, cursor: requested.cursor, textQuery: requested.textQuery,
                object: requested.object, predicate: requested.predicate,
                maxFactSensitivity: Int64(context.maximumSensitivity.rawValue), exportableFactsOnly: context.exportableOnly,
                reviewState: requested.reviewState, eventAfter: requested.eventAfter, eventBefore: requested.eventBefore),
                in: handle)
        }
    }

    public func factTimeline(_ request: AriaV2FactTimelineRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] {
        try validateEstate(request.estateID, context: context)
        let facts = try await kit.recallKGFactTimeline(handle, entity: request.subject)
        // The call's start_date / end_date window over the
        // fact's event time (its filedAt), the same bound fact search applies.
        let window = try await AriaV2EventWindow.window()
        let matching = facts.filter {
            (window?.contains($0.filedAt) ?? true)
                && $0.subject == request.subject && (request.predicate == nil || $0.predicate == request.predicate)
        }
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        return try await factProjections(matching, context: context, limit: request.limit, gate: &gate)
    }

    private static func matches(_ fact: KGFact, query: String?, subject: String?, predicate: String?, object: String?) -> Bool {
        if let subject, fact.subject != subject { return false }
        if let predicate, fact.predicate != predicate { return false }
        if let object, fact.object != object { return false }
        guard let query else { return true }
        let lower = query.lowercased()
        return fact.subject.lowercased().contains(lower) || fact.predicate.lowercased().contains(lower) || fact.object.lowercased().contains(lower)
    }
}
