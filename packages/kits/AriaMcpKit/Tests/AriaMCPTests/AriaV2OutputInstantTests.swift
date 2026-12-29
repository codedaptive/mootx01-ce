import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
import AriaMCPTestSupport
@testable import AriaMCP

/// The six output-field families covered here floor epoch milliseconds to
/// whole UTC seconds. The vectors are
/// `Tests/Conformance/aria_v2_output_instants.json`, the contract both ports read.
///
/// The test drives five public service entry points (`fileFact`, the canonical
/// branch of `factSearch`, `writeJournal`, `readJournal` and the contradiction
/// hunt), with an injected fixture backend for the knowledge/journal operations.
/// It compares complete timestamp-field strings, not complete wire replies, and
/// reimplements no formatter. Swift is the comparator for the Rust fix, so this
/// test is expected to PASS on the current Swift code; it guards the Swift side
/// against regression.
@Suite("ARIA v2 output instants floor to whole UTC seconds")
struct AriaV2OutputInstantTests {
    private let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!
    private let factID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
    private let sourceID = UUID(uuidString: "cccccccc-cccc-4ccc-8ccc-cccccccccccc")!

    @Test func outputInstantsFloorToWholeUTCSeconds() async throws {
        let fixture = try loadFixture()
        try #require(!fixture.vectors.isEmpty)
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        for vector in fixture.vectors {
            let when = Date(timeIntervalSince1970: Double(vector.epochMillis) / 1000)
            // The typed instant keeps every millisecond. Flooring is applied only
            // where the instant is written to the wire.
            #expect(EpochMillis.from(when) == vector.epochMillis,
                    "typed instant for epoch_millis \(vector.epochMillis)")
            try await assertFileFactInstants(when: when, expected: vector.expected, epochMillis: vector.epochMillis)
            try await assertCanonicalInstants(when: when, expected: vector.expected, epochMillis: vector.epochMillis)
            try await assertJournalInstants(when: when, expected: vector.expected, epochMillis: vector.epochMillis)
            try await assertHuntExpiry(kit: kit, handle: handle, when: when,
                                       expected: vector.expected, epochMillis: vector.epochMillis)
        }
    }

    /// The filing receipt keeps the defaulted event instant, not source metadata.
    private func assertFileFactInstants(when: Date, expected: String, epochMillis: Int64) async throws {
        let service = AriaV2KnowledgeJournalService(
            backend: backend(at: when), context: operationContext(now: when))
        let response = try await service.fileFact(arguments: .object([
            "subject": .string("s"), "predicate": .string("p"), "object": .string("o"),
        ]))
        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(data?["event_time"] == .string(expected), "file_fact event_time for epoch_millis \(epochMillis)")
        #expect(data?["source_filed_at"] == nil)
        #expect(data?["source_event_time"] == nil)
    }

    /// Canonical branch of `moot_fact_search`: the row's `event_time` and the
    /// row's `sourceContext.sourceTimestamp`.
    private func assertCanonicalInstants(when: Date, expected: String, epochMillis: Int64) async throws {
        let page = FactQueryPage(
            facts: [canonicalRecord(at: when)], nextCursor: nil, enumerationComplete: true,
            coverage: .unavailable, snapshotRevision: "rev")
        let service = AriaV2KnowledgeJournalService(
            backend: backend(at: when, canonicalPage: page), context: operationContext(now: when))
        let response = try await service.factSearch(arguments: .object([
            "source_states": .array([.string("current")]),
        ]))
        let row = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?
            .arrayValue?.first?.objectValue
        #expect(row?["event_time"] == .string(expected), "canonical event_time for epoch_millis \(epochMillis)")
        #expect(row?["sourceContext"]?.objectValue?["sourceTimestamp"] == .string(expected),
                "canonical sourceTimestamp for epoch_millis \(epochMillis)")
    }

    /// Journal entries: `written_at` on the written entry and on the read entry.
    private func assertJournalInstants(when: Date, expected: String, epochMillis: Int64) async throws {
        let service = AriaV2KnowledgeJournalService(
            backend: backend(at: when), context: operationContext(now: when))
        let written = try await service.writeJournal(arguments: .object(["content": .string("note")]))
        let writtenData = written.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(writtenData?["written_at"] == .string(expected),
                "write_journal written_at for epoch_millis \(epochMillis)")

        let read = try await service.readJournal(arguments: .object([:]))
        let entries = read.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["entries"]?
            .arrayValue
        #expect(entries?.first?.objectValue?["written_at"] == .string(expected),
                "read_journal written_at for epoch_millis \(epochMillis)")
    }

    /// The hunt's `expires_at` is the analysis issue instant plus the analysis
    /// lifetime. Issuing at `when - lifetime` makes it `when`, so the wire string
    /// must be `when` floored to the second.
    private func assertHuntExpiry(kit: GeniusLocusKit, handle: EstateHandle, when: Date,
                                  expected: String, epochMillis: Int64) async throws {
        let issued = when.addingTimeInterval(-AriaV2Contradictions.analysisLifetime)
        let service = AriaV2ContradictionsService(
            kit: kit, handle: handle,
            context: .init(estateID: handle.estateUUID, callerBinding: "test", authorizationRevision: "test"),
            references: AriaV2ContradictionReferences(),
            now: { issued })
        let response = try await service.hunt(try AriaV2Contradictions.HuntRequest(arguments: .object([:])))
        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(response.objectValue?["isError"] == .bool(false),
                "hunt succeeds for epoch_millis \(epochMillis)")
        #expect(data?["expires_at"] == .string(expected),
                "hunt expires_at for epoch_millis \(epochMillis)")
    }

    /// Reads the shared fixture from `Tests/Conformance`, beside this file's tree.
    private func loadFixture() throws -> OutputInstantFixture {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_output_instants.json")
            .standardizedFileURL
        return try JSONDecoder().decode(OutputInstantFixture.self, from: Data(contentsOf: url))
    }

    /// An empty in-memory estate. The contradiction hunt answers on an estate
    /// with no drawers and no registered vector store.
    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "output-instants-whole-seconds")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (kit, handle)
    }

    /// A backend whose ordinary fact, journal entry and canonical page all carry
    /// the same instant `when`.
    private func backend(at when: Date, canonicalPage: FactQueryPage? = nil) -> OutputInstantBackend {
        OutputInstantBackend(
            fact: AriaV2KnowledgeFact(
                factID: factID, subject: "s", predicate: "p", object: "o", sourceMemoryID: nil,
                eventTime: when, state: "active", sourceFiledAt: when, sourceEventTime: when),
            canonicalPage: canonicalPage,
            journalEntry: AriaV2KnowledgeJournalEntry(agentName: "mcp-agent", entry: "note", writtenAt: when))
    }

    /// One canonical fact row whose filing and source instants are both `when`.
    private func canonicalRecord(at when: Date) -> FactQueryRecord {
        FactQueryRecord(
            fact: KGFact(id: factID.uuidString, subject: "s", predicate: "p", object: "o",
                         sourceDrawerID: sourceID.uuidString, filedAt: when),
            canonicalValue: KGFactCanonicalValue(
                catalogID: "catalog", catalogDigest: "digest", shapeID: "work", predicateID: "works_at",
                valueType: .text, normalizedValue: "Acme", temporalPrecision: nil, assertionKind: .asserted,
                polarity: .positive, modality: .factual, attribution: nil, payloadVersion: 3),
            source: FactSourceContext(
                sourceID: sourceID.uuidString, sourceRevision: "rev", currentState: .current,
                visibleSuccessorIDs: [], sourceTimestamp: when, evidenceAvailable: true))
    }

    private func operationContext(now: Date) -> AriaV2MemoryOperationContext {
        .init(estateID: estateID, callerID: "test", serverIdentity: "test", now: { now })
    }
}

/// The shared vectors. `description` is not read; only `vectors` is decoded.
private struct OutputInstantFixture: Decodable {
    struct Vector: Decodable {
        let epochMillis: Int64
        let expected: String

        private enum CodingKeys: String, CodingKey {
            case epochMillis = "epoch_millis"
            case expected
        }
    }

    let vectors: [Vector]
}

/// The one backend the helpers use. Canonical queries answer with `canonicalPage`,
/// and a nil page makes the service report canonical facts as unavailable.
private struct OutputInstantBackend: AriaV2KnowledgeJournalBackend {
    let fact: AriaV2KnowledgeFact
    let canonicalPage: FactQueryPage?
    let journalEntry: AriaV2KnowledgeJournalEntry

    func canonicalFactQuery(_ query: FactQuery, context: AriaV2MemoryOperationContext,
                            requestedSourceIDs: [String]?, sourceIDExact: String?,
                            subjectExact: String?) async throws -> FactQueryPage? {
        _ = (query, context, requestedSourceIDs, sourceIDExact, subjectExact)
        return canonicalPage
    }

    func connectionSearch(_ request: AriaV2ConnectionSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { [] }
    func connectionMap(_ request: AriaV2ConnectionMapRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { [] }
    func connectionProposals(_ request: AriaV2ConnectionProposalsRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { [] }
    func fileFact(_ request: AriaV2FileFactRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeFact { fact }
    func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { [fact] }
    func retireFact(_ request: AriaV2RetireFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func reviewFact(_ request: AriaV2ReviewFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func factTimeline(_ request: AriaV2FactTimelineRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { [fact] }
    func writeJournal(_ request: AriaV2WriteJournalRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeJournalEntry { journalEntry }
    func readJournal(_ request: AriaV2ReadJournalRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeJournalEntry] { [journalEntry] }
}
