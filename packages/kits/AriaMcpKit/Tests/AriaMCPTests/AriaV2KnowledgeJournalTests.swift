import AriaMCPWire
import Foundation
import Testing
import LocusKit
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 typed knowledge and journal service")
struct AriaV2KnowledgeJournalTests {
    private let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!
    private let factID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
    private let sourceID = UUID(uuidString: "cccccccc-cccc-4ccc-8ccc-cccccccccccc")!

    @Test func ordinaryFactSearchPreservesCanonicalTemplateFields() async throws {
        let raw = #"{"catalogID":"catalog","catalogDigest":"digest","shapeID":"work","predicateID":"works_at","valueType":"text","normalizedValue":"Acme","assertionKind":0,"polarity":"positive","modality":"factual","payloadVersion":3,"templatePayload":{"template":"occupation","parent":"Routine Activities","fields":{"subject":"Jane","employer":"Acme","role":"engineer"},"conversationDate":"2026-09-26","speaker":"user","sourceRowID":"source#0","libraryDigest":"library"}}"#
        let canonical=try JSONDecoder().decode(KGFactCanonicalValue.self,from:Data(raw.utf8))
        let row=AriaV2KnowledgeFact(factID:factID,subject:"Jane",predicate:"works_at",object:"Acme",
            sourceMemoryID:sourceID,eventTime:Date(timeIntervalSince1970:0),state:"active",canonicalValue:canonical)
        let service=AriaV2KnowledgeJournalService(backend:FakeKnowledgeBackend(fact:row),context:context)
        let response=try await service.factSearch(arguments:.object([:]))
        let fact=response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue?.first?.objectValue
        let payload=fact?["canonical_value"]?.objectValue?["templatePayload"]?.objectValue
        #expect(payload?["fields"]?.objectValue?["role"] == .string("engineer"))
        #expect(payload?["conversationDate"] == .string("2026-09-26"))
        #expect(payload?["sourceRowID"] == .string("source#0"))
    }

    @Test func fileFactProjectsTypedRecordWithCanonicalIdentifiers() async throws {
        let response = try await service().fileFact(arguments: .object([
            "subject": .string("decision"),
            "predicate": .string("is"),
            "object": .string("ship"),
            "source_memory_id": .string(sourceID.uuidString.uppercased()),
            "event_time": .string("2026-09-08T00:00:00Z"),
        ]))

        let structured = response.objectValue?["structuredContent"]?.objectValue
        let data = structured?["data"]?.objectValue
        #expect(response.objectValue?["isError"] == .bool(false))
        #expect(structured?["tool"] == .string("moot_file_fact"))
        #expect(data?["fact_id"] == .string(factID.uuidString.lowercased()))
        #expect(data == ["fact_id": .string(factID.uuidString.lowercased()), "state": .string("active")])
        #expect(data?["source_memory_id"] == nil)
        #expect(data?["event_time"] == nil)
    }

    @Test func accessGateRefusesBeforeBackendAndDoesNotExposeResults() async throws {
        let response = try await AriaV2KnowledgeJournalService(
            backend: FakeKnowledgeBackend(fact: fact()), context: context,
            accessGate: RefusingGate()).factSearch(arguments: .object([:]))

        let structured = response.objectValue?["structuredContent"]?.objectValue
        #expect(response.objectValue?["isError"] == .bool(true))
        #expect(structured?["error"]?.objectValue?["code"] == .string("knowledge_not_authorized"))
        #expect(structured?["data"] == nil)
    }

    @Test func unavailableLowerReferencesAreOmittedWithoutSentinelUUIDs() async throws {
        let tunnelID = UUID(uuidString: "dddddddd-dddd-4ddd-8ddd-dddddddddddd")!
        let backend = FakeKnowledgeBackend(
            fact: .init(
                factID: factID, subject: "decision", predicate: "is", object: "ship",
                sourceMemoryID: nil,
                eventTime: ISO8601DateFormatter().date(from: "2026-09-08T00:00:00Z")!, state: "active"),
            tunnels: [.init(tunnelID: tunnelID, fromID: sourceID, toID: nil, kind: "references", lifecycle: "active")]
        )
        let service = AriaV2KnowledgeJournalService(backend: backend, context: context)

        let facts = try await service.factSearch(arguments: .object([:]))
        let fact = facts.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue?.first?.objectValue
        #expect(fact?["source_memory_id"] == nil)
        #expect(fact?["canonical_value"] == nil)

        let connections = try await service.connectionSearch(arguments: .object([
            "memory_id": .string(sourceID.uuidString),
        ]))
        let edge = connections.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["edges"]?.arrayValue?.first?.objectValue
        #expect(edge?["from_id"] == .string(sourceID.uuidString.lowercased()))
        #expect(edge?["to_id"] == nil)
    }

    @Test func connectionProposalsRequestUsesStrictBoundedGrammar() throws {
        #expect(try AriaV2ConnectionProposalsRequest(arguments: .object([:])).limit == 50)
        #expect(try AriaV2ConnectionProposalsRequest(arguments: .object(["limit": .integer(500)])).limit == 500)
        // Above the maximum is clamped, as the connection reads' limit is.
        #expect(try AriaV2ConnectionProposalsRequest(arguments: .object(["limit": .integer(501)])).limit == 500)
        let invalid: [[String: JSONValue]] = [
            ["unknown": .bool(true)], ["limit": .integer(0)],
        ]
        for arguments in invalid {
            #expect(throws: JSONRPCError.self) {
                try AriaV2ConnectionProposalsRequest(arguments: .object(arguments))
            }
        }
    }

    @Test func requestRejectsUnknownArgumentAndInvalidJournalWindow() {
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2FactSearchRequest(arguments: .object(["source_id": .string("not-declared")]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2ReadJournalRequest(arguments: .object([
                "after": .string("2026-09-09T00:00:00Z"),
                "before": .string("2026-09-08T00:00:00Z"),
            ]))
        }
    }

    @Test func factReadsRefuseAForeignEstateBeforeTheBackend() async throws {
        let foreign = JSONValue.string(factID.uuidString)
        for call in [
            { try await service().factSearch(arguments: .object(["estate_id": foreign])) },
            { try await service().factTimeline(arguments: .object(["subject": .string("s"), "estate_id": foreign])) },
        ] as [() async throws -> JSONValue] {
            do {
                _ = try await call()
                Issue.record("a foreign estate must be refused")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
                #expect(error.data?.objectValue?["code"] == .string("invalid_argument"))
                #expect(error.data?.objectValue?["path"] == .string("$.estate_id"))
                #expect(error.message == "The requested estate is unavailable.")
            }
        }
    }

    /// The service renders a backend refusal with its own code on file fact.
    @Test func fileFactRendersSourceUnavailable() async throws {
        let response = try await AriaV2KnowledgeJournalService(
            backend: FakeKnowledgeBackend(fact: fact(), fileFactRefusal: .init(
                code: "source_unavailable", message: "The supplied source memory is not available to this caller.",
                retryable: false)),
            context: context).fileFact(arguments: .object([
                "subject": .string("s"), "predicate": .string("p"), "object": .string("o"),
                "source_memory_id": .string(sourceID.uuidString),
            ]))
        let error = response.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(response.objectValue?["isError"] == .bool(true))
        #expect(error?["code"] == .string("source_unavailable"))
        #expect(error?["retryable"] == .bool(false))
    }

    /// The
    /// service throws the backend refusal instead of rendering it, so the
    /// selected dispatcher reports it as `operation_failed`.
    @Test func missingCanonicalProviderThrowsTheBackendRefusal() async throws {
        do {
            _ = try await service().factSearch(arguments: .object(["source_states": .array([.string("current")])]))
            Issue.record("a provider without canonical facts must fail")
        } catch let failure as AriaV2KnowledgeJournalBackendFailure {
            guard case .refusal(let refusal) = failure else { return }
            #expect(refusal.code == "canonical_fact_query_unavailable")
        }
    }

    /// A canonical fact
    /// search and timeline hand the backend a query carrying the call's
    /// start_date / end_date window (inclusive; a date-only end covers its whole
    /// UTC day), so LocusKit applies it before paging; no window leaves it open.
    @Test func canonicalQueryCarriesTheCallWindow() async throws {
        let capture = CanonicalQueryCapture()
        let service = AriaV2KnowledgeJournalService(
            backend: FakeKnowledgeBackend(fact: fact(), canonicalCapture: capture), context: context)
        let canonical: JSONValue = .object(["source_states": .array([.string("current")])])
        _ = try await service.factSearch(arguments: canonical)
        let open = try #require(await capture.queries.last)
        #expect(open.eventAfter == nil && open.eventBefore == nil)
        let call = AriaV2EventWindowCall()
        await call.configure(start: .string("2022-01-01"), end: .string("2024-06-01"))
        try await AriaV2EventWindow.$call.withValue(call) {
            _ = try await service.factSearch(arguments: canonical)
            _ = try await service.factTimeline(arguments: .object([
                "subject": .string("s"), "source_states": .array([.string("current")])]))
        }
        let queries = await capture.queries
        #expect(queries.count == 3)
        for windowed in queries.dropFirst() {
            #expect(windowed.eventAfter == Date(timeIntervalSince1970: 1_640_995_200))
            let end = try #require(windowed.eventBefore).timeIntervalSince1970
            #expect(abs(end - 1_717_286_399.999) < 0.0005)
        }
    }

    private var context: AriaV2MemoryOperationContext {
        .init(estateID: estateID, callerID: "test", serverIdentity: "test", now: {
            ISO8601DateFormatter().date(from: "2026-09-08T00:00:00Z")!
        })
    }

    private func service() -> AriaV2KnowledgeJournalService {
        .init(backend: FakeKnowledgeBackend(fact: fact()), context: context)
    }

    private func fact() -> AriaV2KnowledgeFact {
        .init(
            factID: factID, subject: "decision", predicate: "is", object: "ship",
            sourceMemoryID: sourceID,
            eventTime: ISO8601DateFormatter().date(from: "2026-09-08T00:00:00Z")!, state: "active")
    }
}

private struct RefusingGate: AriaV2KnowledgeJournalAccessGate {
    func admit(
        _ operation: AriaV2KnowledgeJournalOperation,
        context: AriaV2MemoryOperationContext
    ) async -> AriaV2OperationalRefusal? {
        _ = operation
        _ = context
        return .init(code: "knowledge_not_authorized", message: "Knowledge access is not authorized for this caller.", retryable: false)
    }
}

/// Records every canonical query a test backend receives.
private actor CanonicalQueryCapture {
    var queries: [FactQuery] = []
    func record(_ query: FactQuery) { queries.append(query) }
}

private struct FakeKnowledgeBackend: AriaV2KnowledgeJournalBackend {
    let fact: AriaV2KnowledgeFact
    var tunnels: [AriaV2KnowledgeTunnel] = []
    var fileFactRefusal: AriaV2OperationalRefusal? = nil
    /// When set, the backend answers canonical queries with an empty page and
    /// records each query; nil keeps the protocol's "unavailable" default.
    var canonicalCapture: CanonicalQueryCapture? = nil

    func canonicalFactQuery(_ query: FactQuery, context: AriaV2MemoryOperationContext,
                            requestedSourceIDs: [String]?, sourceIDExact: String?, subjectExact: String?) async throws -> FactQueryPage? {
        guard let canonicalCapture else { return nil }
        await canonicalCapture.record(query)
        return FactQueryPage(facts: [], nextCursor: nil, enumerationComplete: true, coverage: .unavailable, snapshotRevision: "")
    }

    func connectionSearch(_ request: AriaV2ConnectionSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { tunnels }
    func connectionMap(_ request: AriaV2ConnectionMapRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { tunnels }
    func connectionProposals(_ request: AriaV2ConnectionProposalsRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { tunnels }
    func fileFact(_ request: AriaV2FileFactRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeFact {
        if let fileFactRefusal { throw AriaV2KnowledgeJournalBackendFailure.refusal(fileFactRefusal) }
        return fact
    }
    func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { [fact] }
    func retireFact(_ request: AriaV2RetireFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func reviewFact(_ request: AriaV2ReviewFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func factTimeline(_ request: AriaV2FactTimelineRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { [fact] }
    func writeJournal(_ request: AriaV2WriteJournalRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeJournalEntry {
        .init(agentName: "mcp-agent", entry: request.content, writtenAt: request.entryTime ?? context.now())
    }
    func readJournal(_ request: AriaV2ReadJournalRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeJournalEntry] { [] }
}
