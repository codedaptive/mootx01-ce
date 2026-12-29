// AriaV2MemoryListTests+EventTimeOrder.swift: list order by event time, millisecond ties broken by UUID, and paging without repeats or gaps.
import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKitInMemory
import PersistenceKit
import Testing
import ServingLib
@testable import AriaMCP

extension AriaV2MemoryListTests {
    /// Fixed-UUID helper for the event-time vectors: `prefix` fills the first
    /// eight hex digits, so `fixedID("30000000")` is 30000000-0000-4000-8000-000000000000.
    private func fixedID(_ prefix: String) -> UUID {
        UUID(uuidString: "\(prefix)-0000-4000-8000-000000000000")!
    }

    private func fixedIDText(_ prefix: String) -> String {
        fixedID(prefix).uuidString.lowercased()
    }

    /// The memory_id values of one successful list reply, in page order.
    private func memoryIDs(_ result: JSONValue) throws -> [String] {
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let memories = try #require(data["memories"]?.arrayValue)
        return memories.compactMap { $0.objectValue?["memory_id"]?.stringValue }
    }

    /// Rows list newest event first: `eventTime` descending, not memory_id order.
    @Test func listOrdersNewestEventTimeFirst() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [
                row(fixedID("30000000"), subject: "middle", eventTime: instant(ms: 2000)),
                row(fixedID("10000000"), subject: "oldest", eventTime: instant(ms: 1000)),
                row(fixedID("20000000"), subject: "newest", eventTime: instant(ms: 3000)),
            ]))
        let result = try await service(provider: provider).list(arguments: .object([
            "wing": .string("Agentic Memory"),
        ]))
        let ids = try memoryIDs(result)
        #expect(ids == [fixedIDText("20000000"), fixedIDText("30000000"), fixedIDText("10000000")])
    }

    /// Rows with equal event times are ordered by memory_id UUID bytes ascending.
    @Test func listBreaksEventTimeTiesByUUIDAscending() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [
                row(fixedID("f0000000"), subject: "f", eventTime: instant(ms: 5000)),
                row(fixedID("10000000"), subject: "one", eventTime: instant(ms: 5000)),
                row(fixedID("80000000"), subject: "eight", eventTime: instant(ms: 4000)),
            ]))
        let result = try await service(provider: provider).list(arguments: .object([
            "wing": .string("Agentic Memory"),
        ]))
        let ids = try memoryIDs(result)
        #expect(ids == [fixedIDText("10000000"), fixedIDText("f0000000"), fixedIDText("80000000")])
    }

    /// Event times compare at the whole millisecond the estate stores, rounded to
    /// the nearest. 1.0001 s and 1.0004 s both round to stored millisecond 1000,
    /// so they tie and the UUID tie-break decides (a0000000 first). A sort on the
    /// full-precision instant would list b0000000 first, because its instant is
    /// later.
    @Test func listComparesEventTimeAtWholeMillisecondsBeforeTheUUIDTieBreak() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [
                row(fixedID("b0000000"), subject: "later", eventTime: Date(timeIntervalSince1970: 1.0004)),
                row(fixedID("a0000000"), subject: "earlier", eventTime: Date(timeIntervalSince1970: 1.0001)),
            ]))
        let result = try await service(provider: provider).list(arguments: .object([
            "wing": .string("Agentic Memory"),
        ]))
        let ids = try memoryIDs(result)
        #expect(ids == [fixedIDText("a0000000"), fixedIDText("b0000000")])
    }

    /// Two rows one stored millisecond apart order by that millisecond, not by the
    /// UUID tie-break. The later stored millisecond (...002) must list first even
    /// though its memory_id sorts after the earlier row's (...001). The sort key is
    /// the stored millisecond itself: ISO8601 reads some stored milliseconds back a
    /// hair below their exact value on the Double scale, and a key taken from that
    /// Double can land on the wrong side of a whole millisecond.
    @Test func listOrdersAdjacentStoredMillisecondsByTheMillisecond() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [
                row(fixedID("10000000"), subject: "earlier", eventTime: ISO8601.date(epochMilliseconds: 1_700_000_000_001)),
                row(fixedID("20000000"), subject: "later", eventTime: ISO8601.date(epochMilliseconds: 1_700_000_000_002)),
            ]))
        let result = try await service(provider: provider).list(arguments: .object([
            "wing": .string("Agentic Memory"),
        ]))
        let ids = try memoryIDs(result)
        #expect(ids == [fixedIDText("20000000"), fixedIDText("10000000")])
    }

    /// Paging with limit 2 walks the event-time order from the first page to the
    /// last, following each returned cursor. Each row appears exactly once. The
    /// three rows at 8000 ms are ordered by UUID: 20000000, 40000000, 60000000.
    @Test func pagingWalksEventTimeOrderWithoutRepeatsOrGaps() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [
                row(fixedID("50000000"), subject: "a", eventTime: instant(ms: 9000)),
                row(fixedID("60000000"), subject: "b", eventTime: instant(ms: 8000)),
                row(fixedID("20000000"), subject: "c", eventTime: instant(ms: 8000)),
                row(fixedID("40000000"), subject: "d", eventTime: instant(ms: 8000)),
                row(fixedID("10000000"), subject: "e", eventTime: instant(ms: 7000)),
            ]))
        let session = AriaV2MemoryListCursorSession()
        var pages: [[String]] = []
        var cursor: String?
        // Bounded so that a cursor which never clears fails the test instead of hanging it.
        for _ in 0..<5 {
            var arguments: [String: JSONValue] = [
                "wing": .string("Agentic Memory"), "limit": .integer(2),
            ]
            if let cursor { arguments["cursor"] = .string(cursor) }
            let result = try await service(provider: provider, session: session).list(arguments: .object(arguments))
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            pages.append(try memoryIDs(result))
            cursor = data["next_cursor"]?.stringValue
            if cursor == nil { break }
        }
        #expect(pages == [
            [fixedIDText("50000000"), fixedIDText("20000000")],
            [fixedIDText("40000000"), fixedIDText("60000000")],
            [fixedIDText("10000000")],
        ])
        let walked = pages.flatMap { $0 }
        #expect(walked == [
            fixedIDText("50000000"), fixedIDText("20000000"), fixedIDText("40000000"),
            fixedIDText("60000000"), fixedIDText("10000000"),
        ])
        #expect(walked.count == 5)
        #expect(Set(walked).count == walked.count)
        #expect(cursor == nil)
    }
}
