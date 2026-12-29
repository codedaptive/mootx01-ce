import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Synchronization
import Testing
@_spi(Testing) @testable import GeniusLocusKit

/// A cancelled fact batch stops before its next model wave. The
/// batch prefetches stage by stage (every source's finder pass, then every
/// Tiny generation, then every judge score); cancelling its task during the
/// finder wave leaves the next source's finder pass and the whole Tiny wave
/// uncalled, and the batch throws `CancellationError`. Rust twin:
/// `fact_batch_cancellation_tests.rs`.
@Suite("Fact batch cancellation", .serialized)
struct FactBatchCancellationTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)

    /// A call count shared with the stubs.
    final class Count: Sendable {
        private let value = Mutex(0)
        func add() { value.withLock { $0 += 1 } }
        var current: Int { value.withLock { $0 } }
    }

    /// One span per source, routed to `residence`. Its first finder call
    /// cancels the task running the batch, standing in for a host that
    /// cancels mid-wave.
    struct CancellingSelector: FactSpanListSelector {
        let finds: Count
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] {
            finds.add()
            withUnsafeCurrentTask { $0?.cancel() }
            return [.init(template: "residence", confidence: 1)]
        }
    }

    @Test("a cancelled batch stops before its next model wave")
    func cancelledBatchStopsBeforeItsNextModelWave() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "fact-batch-cancellation")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)

        let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates")
            .standardizedFileURL
        let library = try FactTemplateLibrary(directory: conformance, digest: "cancellation")
        let selector = CancellingSelector(finds: Count())
        let generations = Count()
        let extractor = SelectedTinyFactExtractor(
            spec: FactExtractorModelSpec(providerID: "test", modelID: "tiny", modelVersion: "1",
                schemaVersion: "cancellation-v1", extractorKind: .specializedModel,
                maximumInputCharacters: 100_000, maximumFactsPerSource: 64),
            library: library, selector: selector) { _, _ in
                generations.add()
                return #"{"residence": []}"#
            }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "cancellation-v1", for: handle)
        for (i, text) in ["Maya lives in Lisbon.", "Olga lives in Porto."].enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "cancellation",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture", embeddingModelID: "fixture-v1",
                sensitivity: .normal, lineageID: UUID(), eventTime: now), now: now.addingTimeInterval(TimeInterval(i)))
        }

        let batch = Task { try await kit.runFactExtractionBatch(handle, limit: 2, now: now) }
        let outcome = await batch.result

        #expect(throws: CancellationError.self) { try outcome.get() }
        #expect(selector.finds.current == 1, "the second source's finder pass never runs")
        #expect(generations.current == 0, "the Tiny wave never runs")
        try await kit.close(handle)
    }
}
