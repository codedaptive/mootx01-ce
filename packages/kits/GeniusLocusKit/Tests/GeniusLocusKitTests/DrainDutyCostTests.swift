import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// The post-import drain pays each derived-signal duty in work that grows
/// with the estate, not with the estate times the number of batches:
/// - the attached content source resolves a batch of ids in one drawer query
///   per chunk, not one query per id;
/// - a room whose topic build is refused pays nothing, so the settle loop
///   ends, and the owed rooms after it are still built;
/// - the room-topics and wing-lexicon drains read each room's or wing's
///   drawers a bounded number of times over the whole drain: the census is
///   counted once and settled scope by scope, never recounted per batch.
/// Twin of Rust `drain_duty_cost_tests`. `CountingStorage` is the
/// drawer-read counter of `GeniusLocusKitTestSupport`.
@Suite("Drain duty cost")
struct DrainDutyCostTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_100)

    private struct Env {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let storage: CountingStorage
        let corpus: CorpusContentEngine
    }

    private func env() async throws -> Env {
        let owner = OwnerCredentials(ownerIdentifier: "drain-duty-cost")
        let storage = CountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        return Env(kit: kit, handle: handle, storage: storage, corpus: corpus)
    }

    /// Capture `texts` into `wing`/`room` as one batch, index each drawer in
    /// the estate's attached corpus, and re-bin the room so its drawers sit in
    /// chests (the topic cohort reads chest drawers only).
    @discardableResult
    private func file(_ env: Env, wing: String, room: String, _ texts: [String]) async throws -> [String] {
        let frames = texts.map { CaptureFrame(content: $0, channel: .typed, room: room, latticeAnchor: .udc("100"),
            addedBy: "drain-duty-cost", embeddingModelID: "deterministic", wing: wing) }
        let drawers = try await env.kit.captureBatch(env.handle, frames, now: now)
        for drawer in drawers { try await env.corpus.indexContent(id: drawer.id, now: now) }
        _ = try await env.kit.estate(for: env.handle).rebinRoom(wing: wing, room: room, now: now)
        return drawers.map(\.id)
    }

    private func texts(_ prefix: String, _ count: Int) -> [String] {
        (0..<count).map { "\(prefix) harbour ferry \(prefix)tide timetable \($0) \(prefix)crossing" }
    }

    /// Pay `kind` until settled; a loop past `cap` batches is a loop that
    /// does not end, failed rather than hung.
    private func settle(_ env: Env, _ kind: DutyKind, cap: Int) async throws -> Int {
        var batches = 0
        var paid = 0
        while true {
            let report = try await env.kit.drainDutyOnce(kind, in: env.handle, now: now)
            paid += report.unitsPaid
            if report.jobsRun > 0 { batches += 1 }
            try #require(batches <= cap, "\(kind): the settle loop ran \(batches) batches and does not end")
            if report.jobsRun == 0 || !report.madeProgress || report.remainingDebt == 0 { return paid }
        }
    }

    @Test func locusSourceResolvesABatchInOneDrawerQuery() async throws {
        let env = try await env()
        let ids = try await file(env, wing: "batch", room: "notes", texts("batch", 50))
        let source = LocusDrawerCorpusContentSource(estate: try await env.kit.estate(for: env.handle))
        let (records, reads) = try await env.storage.reads.measure { try await source.records(for: ids) }
        #expect(reads.calls == 1, "fifty ids are one drawer query, not one query per id")
        #expect(records.count == 50)
        for id in ids {
            let single = try await source.record(for: id)
            #expect(records[id] == single, "the batch answers what the single read answers")
        }
    }

    @Test func aRefusedRoomPaysNothingAndTheRoomsAfterItAreBuilt() async throws {
        let env = try await env()
        // No letters or digits: the room's topic vocabulary is empty and its
        // build is refused every time it is attempted.
        try await file(env, wing: "rooms", room: "blank", ["!!! ???", "... ---", "*** ###"])
        try await file(env, wing: "rooms", room: "alpha", texts("alpha", 3))
        try await file(env, wing: "rooms", room: "beta", texts("beta", 3))
        #expect(try await env.kit.dutyDebt(.roomTopics, in: env.handle, now: now) == 3)
        let paid = try await settle(env, .roomTopics, cap: 10)
        #expect(paid == 2, "alpha and beta are built; the refused room pays nothing")
        #expect(try await env.kit.dutyDebt(.roomTopics, in: env.handle, now: now) == 1, "the refused room is still owed")
        #expect(try await settle(env, .roomTopics, cap: 10) == 0, "a second drain finds nothing it can build")
    }

    /// Drawer-table queries made by one room-topics drain of `rooms` rooms.
    private func roomTopicDrainQueries(rooms: Int) async throws -> Int {
        let env = try await env()
        for room in 0..<rooms { try await file(env, wing: "rooms", room: "room-\(room)", texts("r\(room)", 3)) }
        let (paid, reads) = try await env.storage.reads.measure { try await settle(env, .roomTopics, cap: rooms + 1) }
        #expect(paid == rooms, "every room is built")
        #expect(try await env.kit.dutyDebt(.roomTopics, in: env.handle, now: now) == 0)
        return reads.calls
    }

    @Test func roomTopicDrainReadsEachRoomABoundedNumberOfTimes() async throws {
        // A room read is one drawer query per parent (the room and each
        // chest), so the bound is per room of the small drain: tripling the
        // rooms at most triples the queries. A census recounted per batch made
        // it grow with rooms squared.
        let four = try await roomTopicDrainQueries(rooms: 4)
        let twelve = try await roomTopicDrainQueries(rooms: 12)
        #expect(twelve <= 3 * four, "4 rooms: \(four) drawer queries, 12 rooms: \(twelve); the drain must grow with the rooms, not their square")
    }

    /// Drawer-table queries made by one wing-lexicon drain of `wings` wings.
    private func wingLexiconDrainQueries(wings: Int) async throws -> Int {
        let env = try await env()
        for wing in 0..<wings { try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 3)) }
        let (paid, reads) = try await env.storage.reads.measure { try await settle(env, .wingLexicon, cap: wings + 1) }
        #expect(paid == wings, "every wing is built")
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 0)
        return reads.calls
    }

    @Test func wingLexiconDrainReadsEachWingABoundedNumberOfTimes() async throws {
        // Tripling the wings at most triples the drawer queries; a census
        // recounted per batch made them grow with wings squared.
        let four = try await wingLexiconDrainQueries(wings: 4)
        let twelve = try await wingLexiconDrainQueries(wings: 12)
        #expect(twelve <= 3 * four, "4 wings: \(four) drawer queries, 12 wings: \(twelve); the drain must grow with the wings, not their square")
    }
}

private extension GeniusLocusKit {
    /// One pass of the settle loop: `payDutyUntilSettled` is this pair in a
    /// loop, written out here so a loop that does not end fails the test
    /// instead of hanging it.
    func drainDutyOnce(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDrainReport {
        _ = try await enqueueDuty(kind, in: handle, now: now)
        return try await drainDuty(kind, in: handle, now: now)
    }
}
