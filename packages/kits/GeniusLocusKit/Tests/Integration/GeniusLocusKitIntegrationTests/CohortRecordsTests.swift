import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Cohort records")
struct CohortRecordsTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_100)

    private func fixture() async throws -> (GeniusLocusKit, EstateHandle, CountingStorage, [String]) {
        let owner = OwnerCredentials(ownerIdentifier: "cohort-records")
        let storage = CountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let frames = ["Harbour ferry at dawn", "Tide rises at noon", "Lighthouse shines at night"].map {
            CaptureFrame(content: $0, channel: .typed, room: "notes", latticeAnchor: .udc("100"),
                addedBy: "cohort-records", embeddingModelID: "deterministic", wing: "cohort")
        }
        let drawers = try await kit.captureBatch(handle, frames, now: now)
        return (kit, handle, storage, drawers.map(\.id))
    }

    @Test func attachedRecordsMatchTheSource() async throws {
        let (kit, handle, _, ids) = try await fixture()
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        let estate = try await kit.estate(for: handle)
        _ = try await estate.setSSCFacts("place: harbour", for: ids[0], now: now)
        let rows = try await estate.drawersIn(wing: "cohort")
        #expect(rows.count == 3)
        let records = try await GeniusLocusKit.cohortRecords(rows, corpus: corpus)
        let source = LocusDrawerCorpusContentSource(estate: estate)
        #expect(records == (try await source.records(for: ids)))
        #expect(records.count == 3)
        let first = try #require(records[ids[0]])
        #expect(first.text == "Harbour ferry at dawn")
        #expect(first.revision == 1)
        #expect(first.sscFacts == "place: harbour")
    }

    @Test func attachedRecordsReadNoDrawerRows() async throws {
        let (kit, handle, storage, ids) = try await fixture()
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        let estate = try await kit.estate(for: handle)
        let rows = try await estate.drawersIn(wing: "cohort")
        #expect(rows.count == 3)
        let (records, reads) = try await storage.reads.measure {
            try await GeniusLocusKit.cohortRecords(rows, corpus: corpus)
        }
        #expect(records.count == 3)
        #expect(reads.rows == 0)
        #expect(reads.calls == 0)

        let source = LocusDrawerCorpusContentSource(estate: estate)
        let (sourceRecords, sourceReads) = try await storage.reads.measure {
            try await source.records(for: ids)
        }
        #expect(sourceRecords.count == 3)
        #expect(sourceReads.calls > 0)
        #expect(sourceReads.rows > 0)
    }

    @Test func standaloneRecordsComeFromTheCorpusStore() async throws {
        let (kit, handle, storage, ids) = try await fixture()
        let corpus = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        let documents = CorpusDocumentStore(storage: storage)
        try await documents.put("A separate standalone document", id: ids[0], now: now)
        let rows = try await kit.estate(for: handle).drawersIn(wing: "cohort")
        let records = try await GeniusLocusKit.cohortRecords(rows, corpus: corpus)
        #expect(records.count == 1)
        #expect(records[ids[0]]?.text == "A separate standalone document")
    }

    @Test func attachedRecordsOmitDatasetHandleDrawers() async throws {
        let (kit, handle, _, ids) = try await fixture()
        let datasetFrame = CaptureFrame(content: "dataset handle text", channel: .typed, room: "notes",
            latticeAnchor: .udc("100"), addedBy: "cohort-records",
            embeddingModelID: datasetHandleEmbeddingModelID, wing: "cohort")
        let dataset = try #require(try await kit.captureBatch(handle, [datasetFrame], now: now).first)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        let estate = try await kit.estate(for: handle)
        let rows = try await estate.drawersIn(wing: "cohort")
        #expect(rows.count == 4)
        let datasetRow = try #require(rows.first { $0.id == dataset.id })
        #expect(datasetRow.contentKind != .dataset)
        let source = LocusDrawerCorpusContentSource(estate: estate)
        let sourceRecords = try await source.records(for: ids + [dataset.id])
        let records = try await GeniusLocusKit.cohortRecords(rows, corpus: corpus)
        #expect(sourceRecords.count == 3)
        #expect(sourceRecords[dataset.id] == nil)
        #expect(records == sourceRecords)
        #expect(records[dataset.id] == nil)
        #expect(records[ids[0]]?.text == "Harbour ferry at dawn")
    }

    @Test func attachedRecordsOmitEmptyDrawerContent() async throws {
        let (kit, handle, storage, ids) = try await fixture()
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        _ = try await storage.rowStore.update(table: "drawers", values: ["content": .text("")],
            where: .idEq(Column(table: "drawers", name: "id"), ids[0]))
        let estate = try await kit.estate(for: handle)
        let rows = try await estate.drawersIn(wing: "cohort")
        #expect(rows.count == 3)
        let records = try await GeniusLocusKit.cohortRecords(rows, corpus: corpus)
        let source = LocusDrawerCorpusContentSource(estate: estate)
        let sourceRecords = try await source.records(for: ids)
        #expect(records == sourceRecords)
        #expect(records.count == 2)
        #expect(records[ids[0]] == nil)
        #expect(sourceRecords[ids[0]] == nil)
    }
}
