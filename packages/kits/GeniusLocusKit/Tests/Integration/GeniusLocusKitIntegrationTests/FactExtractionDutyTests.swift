import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("Source-grounded fact extraction duty", .serialized)
struct FactExtractionDutyTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    func openEstate(
        owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(
            storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    func spec(_ kind: FactExtractorKind = .specializedModel) -> FactExtractorModelSpec {
        FactExtractorModelSpec(
            providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: kind, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
    }

    func capture(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, content: String
    ) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: content, channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test",
            embeddingModelID: "test-v1", eventTime: now), now: now)
    }

    func library(_ bits: [String: Int], digest: String) throws -> FactTemplateLibrary {
        try FactTemplateLibrary(definitions: bits.map { template, bit in
            try JSONDecoder().decode(FactTemplateDefinition.self, from: JSONSerialization.data(withJSONObject: [
                "schema_version": 2, "template": template, "parent": "Test", "shape": "factoid", "bit": bit,
                "fields": ["subject", "value", "qualifier"],
                "field_types": ["subject": "string", "value": "string", "qualifier": "string"],
                "required_fields": ["subject", "value"], "variants": [String: Any](), "slot_map": [String: Any](),
                "fixed": [String: Any](), "extras": [String](),
                "projection": ["subject": ["subject"], "predicates": [["predicate": "other_fact", "object": "value"]]]] as [String: Any]))
        }, digest: digest)
    }

    /// Always lists every template of the library it is built for.
    struct AllTemplates: FactSpanListSelector {
        let templates: [String]
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] {
            FactFinderList.ordered(templates.map { FactTemplateFinding(template: $0, confidence: 1) })
        }
    }

    /// Fires once, so a model called for several chunks or passes mutates
    /// once; counts every model call, so a test can see fresh inference.
    actor Latch {
        private var fired = false
        private(set) var calls = 0
        func fire() -> Bool { calls += 1; defer { fired = true }; return !fired }
    }

    /// The per-source reason in a source's fact-extraction checkpoint.
    func checkpointReason(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> String? {
        let queue = try #require(await kit.dreamingQueues[handle])
        for payload in try await QueueCheckpointStore(queue: queue).payloads(stream: GeniusLocusKit.factWorkStream) {
            let state = try JSONDecoder().decode(FactExtractionProgress.self, from: payload)
            if state.sourceID == sourceID { return state.reason }
        }
        return nil
    }

    /// Staged fact-extraction publication results for `sourceID` that no
    /// acceptance pointer names: what a declined or refused publication would
    /// leave behind. The duty's attempt records (no artifact, coverage not
    /// complete) are not publications and are never discarded.
    func unacceptedFactResults(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> Int {
        let rows = try #require(await kit.storages[handle]).rowStore
        let accepted = Set(try await rows.query(table: "derivation_acceptance", where: nil, orderBy: [], limit: nil, offset: nil)
            .compactMap { row -> String? in if case let .text(id)? = row["result_id"] { id } else { nil } })
        return try await factResults(kit, handle, sourceID: sourceID).filter { result in
            !accepted.contains(result.resultID) && (!result.artifactRefs.isEmpty || result.coverage.complete)
        }.count
    }

    /// Every staged fact-extraction result for `sourceID`, attempt records included.
    func factResults(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> [DerivationResult] {
        let rows = try #require(await kit.storages[handle]).rowStore
        return try await rows.query(table: "derivation_results", where: .and([
            .eq(Column(table: "derivation_results", name: "source_id"), .text(sourceID)),
            .eq(Column(table: "derivation_results", name: "task_id"), .text(FactDerivationAdapter.taskID)),
        ]), orderBy: [], limit: nil, offset: nil).map { row in
            guard case let .blob(bytes)? = row["envelope"] else { throw DerivationStoreError.invalid("envelope") }
            return try JSONDecoder().decode(DerivationResult.self, from: bytes)
        }
    }

    /// The duty's attempt records for `sourceID`: no artifact, coverage not complete.
    func attemptRecords(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> [DerivationResult] {
        try await factResults(kit, handle, sourceID: sourceID).filter { $0.artifactRefs.isEmpty && !$0.coverage.complete }
    }

    /// The checkpoint of a source's fact extraction.
    func checkpoint(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> FactExtractionProgress? {
        let queue = try #require(await kit.dreamingQueues[handle])
        return try await QueueCheckpointStore(queue: queue).payloads(stream: GeniusLocusKit.factWorkStream)
            .map { try JSONDecoder().decode(FactExtractionProgress.self, from: $0) }
            .first { $0.sourceID == sourceID }
    }

    /// Test seam: rewrites a source's fact checkpoint in place.
    func seedCheckpoint(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String,
                                _ change: (inout FactExtractionProgress) -> Void) async throws {
        let store = try QueueCheckpointStore(queue: try #require(await kit.dreamingQueues[handle]))
        for payload in try await store.payloads(stream: GeniusLocusKit.factWorkStream) {
            var state = try JSONDecoder().decode(FactExtractionProgress.self, from: payload)
            guard state.sourceID == sourceID else { continue }
            change(&state)
            #expect(try await store.compareAndSwap(id: GeniusLocusKit.factWorkID(sourceID), stream: GeniusLocusKit.factWorkStream,
                expected: payload, payload: JSONEncoder().encode(state), stamp: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)))
            return
        }
        Issue.record("no fact checkpoint for \(sourceID)")
    }

    /// The fact sentence that opens the two-window source.
    private static let twoWindowFact = "Jack's birthday is June 20th."

    /// The two-window source's content: the fact, then filler that fills a second window.
    static let twoWindowText = twoWindowFact + " " + String(repeating: "é😀 Background material. ", count: 40)

    /// Activates the extractor `twoWindowSource` describes under `recipe` and returns
    /// its fact-window call tally.
    func activateTwoWindowExtractor(_ kit: GeniusLocusKit, _ handle: EstateHandle, recipe: String,
                                            answering: Int = .max) async throws -> Tally {
        let factText = Self.twoWindowFact
        let model = FactExtractorModelSpec(providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 700, maximumFactsPerSource: 8)
        let factCalls = Tally()
        let extractor = ClosureFactExtractor(spec: model) { request in
            let window = request.sourceText.contains(factText)
            let call = window ? await factCalls.record() : 0
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: window && call <= answering ? [FactCandidate(subject: "Jack", predicate: "birthday",
                    object: "June 20th", evidenceQuote: factText, confidence: 0.97)] : [])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: recipe, for: handle)
        return factCalls
    }

    /// Counts a relibrary generator's answers that carry the fact.
    final class RelibraryCalls: @unchecked Sendable {
        private let lock = NSLock(); private var count = 0
        func add() { lock.lock(); count += 1; lock.unlock() }
        var value: Int { lock.lock(); defer { lock.unlock() }; return count }
    }

    /// The occupation template under library `digest`, over two 700-character
    /// windows, answering the fact whenever the span holds "Acme".
    func relibraryExtractor(_ digest: String, _ calls: RelibraryCalls) throws -> SelectedTinyFactExtractor {
        let library = try FactTemplateLibrary(definitions: [JSONDecoder().decode(FactTemplateDefinition.self,
            from: JSONSerialization.data(withJSONObject: [
                "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
                "fields": ["subject", "value", "qualifier"],
                "field_types": ["subject": "string", "value": "string", "qualifier": "string"],
                "required_fields": ["subject", "value"],
                "variants": [String: Any](), "fixed": [String: Any](), "extras": [String](),
                "slot_map": ["subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]],
                "projection": ["subject": ["subject"], "predicates": [["predicate": "works_at", "object": "qualifier"],
                                                                     ["predicate": "has_role", "object": "value"]]]] as [String: Any]))],
            digest: digest)
        let model = spec()
        // 700 characters: the source is two chunks, so the first batch stages and does not publish.
        let narrow = FactExtractorModelSpec(providerID: model.providerID, modelID: model.modelID,
            modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, extractorKind: model.extractorKind,
            maximumInputCharacters: 700, maximumFactsPerSource: model.maximumFactsPerSource)
        return SelectedTinyFactExtractor(spec: narrow, library: library,
            selector: AllTemplates(templates: ["occupation"])) { prompt, _ in
            guard prompt.contains("Acme") else { return #"{"occupation":[]}"# }
            calls.add()
            return #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
        }
    }

    /// Counts attempts and records what each saw.
    actor Tally {
        private(set) var states: [State] = []
        var count: Int { states.count }
        @discardableResult func record(_ state: State = .active) -> Int { states.append(state); return states.count }
    }
}
