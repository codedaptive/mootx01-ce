import AriaMCPWire
import Foundation
import LocusKit
import ServingLib

/// Fact filing, search, retirement, review and timeline as v2 envelopes.
extension AriaV2KnowledgeJournalService {
    public func fileFact(_ request: AriaV2FileFactRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.fileFact, context: context) { return Self.refusal(.fileFact, refusal) }
        do {
            let fact = try await backend.fileFact(request, context: context)
            let reply = AriaV2FactFilingConfirmation.file(
                arguments: .object(request.eventTime.map { ["event_time": .string(Self.iso8601($0))] } ?? [:]),
                server: .object([
                    "fact_id": .string(Self.id(fact.factID)), "state": .string(fact.state),
                    "event_time": .string(Self.iso8601(fact.eventTime)),
                ]))
            return Self.success(.fileFact, effect: .write, data: reply.data, text: reply.text)
        } catch let failure as AriaV2KnowledgeJournalBackendFailure {
            switch failure {
            case .refusal(let refusal): return Self.refusal(.fileFact, refusal)
            }
        }
    }

    public func factSearch(_ request: AriaV2FactSearchRequest) async throws -> JSONValue {
        try await factSearch(request, sourceIDExact: nil, subjectExact: nil)
    }

    public func factSearch(
        _ request: AriaV2FactSearchRequest,
        sourceIDExact: String?,
        subjectExact: String?
    ) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.factSearch, context: context) { return Self.refusal(.factSearch, refusal) }
        if let estateID = request.estateID, estateID != context.estateID {
            throw AriaV2InvalidArgument(path: "estate_id", message: "The requested estate is unavailable.").jsonRPCError
        }
        if let canonical = request.canonicalQuery {
            let page = try await canonicalPage(canonical, requestedSourceIDs: canonical.sourceIDs,
                                               sourceIDExact: sourceIDExact, subjectExact: subjectExact,
                                               reviewState: request.reviewState)
            return Self.success(.factSearch, effect: .read, data: Self.factQueryPage(page),
                                text: "Read \(page.facts.count) authorized canonical facts.")
        }
        let facts = try await backend.factSearch(
            request,
            context: context,
            sourceIDExact: sourceIDExact,
            subjectExact: subjectExact
        )
        return Self.success(.factSearch, effect: .read, data: .object(["facts": .array(facts.map(Self.fact))]), text: "Found \(facts.count) authorized facts.")
    }

    public func retireFact(_ request: AriaV2RetireFactRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.retireFact, context: context) { return Self.refusal(.retireFact, refusal) }
        try await backend.retireFact(request, context: context)
        let factID: JSONValue = .object(["fact_id": .string(Self.id(request.factID))])
        let reply = AriaV2FactFilingConfirmation.retire(arguments: factID, server: factID)
        return Self.success(.retireFact, effect: .write, data: reply.data, text: reply.text)
    }

    public func reviewFact(_ request: AriaV2ReviewFactRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.reviewFact, context: context) { return Self.refusal(.reviewFact, refusal) }
        do {
            try await backend.reviewFact(request, context: context)
        } catch let failure as AriaV2KnowledgeJournalBackendFailure {
            switch failure {
            case .refusal(let refusal): return Self.refusal(.reviewFact, refusal)
            }
        }
        let review: JSONValue = .object([
            "fact_id": .string(Self.id(request.factID)), "decision": .string(request.decision.rawValue),
        ])
        let reply = AriaV2FactFilingConfirmation.review(arguments: review, server: review)
        return Self.success(.reviewFact, effect: .write, data: reply.data, text: reply.text)
    }

    public func factTimeline(_ request: AriaV2FactTimelineRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.factTimeline, context: context) { return Self.refusal(.factTimeline, refusal) }
        if let estateID = request.estateID, estateID != context.estateID {
            throw AriaV2InvalidArgument(path: "estate_id", message: "The requested estate is unavailable.").jsonRPCError
        }
        if let canonical = request.canonicalQuery {
            let page = try await canonicalPage(canonical, requestedSourceIDs: canonical.sourceIDs,
                                               sourceIDExact: nil, subjectExact: nil)
            return Self.success(.factTimeline, effect: .read, data: Self.factQueryPage(page),
                                text: "Read \(page.facts.count) authorized canonical facts.")
        }
        let facts = try await backend.factTimeline(request, context: context)
        return Self.success(.factTimeline, effect: .read, data: .object(["facts": .array(facts.map(Self.fact))]), text: "Read \(facts.count) authorized facts.")
    }

    private func canonicalPage(_ request: AriaV2CanonicalFactQuery, requestedSourceIDs: [String]?,
                               sourceIDExact: String?, subjectExact: String?,
                               reviewState: KGFactReviewState? = nil) async throws -> FactQueryPage {
        // The call's start_date / end_date window bounds a
        // canonical query too, as the help text promises for moot_fact_search
        // and moot_fact_timeline. It goes into the query, so LocusKit applies it
        // before paging and the cursor binds it.
        let window = try await AriaV2EventWindow.window()
        let query = FactQuery(catalogID: request.catalogID, shapeID: request.shapeID,
            predicateIDs: request.predicates, subject: request.subject,
            sourceStates: Set(request.sourceStates), assertionKinds: Set(request.assertionKinds),
            polarities: Set(request.polarities), modalities: Set(request.modalities),
            limit: request.limit, cursor: request.cursor, textQuery: request.textQuery,
            object: request.object, predicate: request.predicate,
            maxFactSensitivity: Int64(context.maximumSensitivity.rawValue), exportableFactsOnly: context.exportableOnly,
            reviewState: reviewState, eventAfter: window?.start, eventBefore: window?.end)
        guard let page = try await backend.canonicalFactQuery(query, context: context,
            requestedSourceIDs: requestedSourceIDs, sourceIDExact: sourceIDExact,
            subjectExact: subjectExact) else {
            throw AriaV2KnowledgeJournalBackendFailure.refusal(.init(
                code: "canonical_fact_query_unavailable",
                message: "Canonical fact enumeration is unavailable for this provider.", retryable: false))
        }
        return page
    }
}
