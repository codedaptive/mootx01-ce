// LiveDaemonClientV2ParserTests+Paging.swift
//
// LiveDaemonClient paging and batch get against the recorded fixtures.
// Part of the Harness Memory Mode tests; the suite is declared in LiveDaemonClientV2ParserTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension LiveDaemonClientV2ParserTests {

    // MARK: Paging and batch get

    @Test("listMemories pages with the server cursor and fetches records in chunks of 50")
    func listMemoriesPagesAndBatches() async throws {
        let fx = try pageFixtures()
        #expect(fx.rows.count == 207)
        QueuedResponseProtocol.enqueue([(200, fx.page1), (200, fx.page2)] + (try makeGetFrames(rows: fx.rows)))
        let client = makeQueuedClient()

        let records = try await client.listMemories(locationPrefix: "harness-import/")

        #expect(records.count == 207)
        #expect(records.map(\.id) == fx.rows.map(\.id), "records follow server order")
        #expect(records.allSatisfy { $0.location.hasPrefix("harness-import/bigslug/") })

        let lists = QueuedResponseProtocol.requests(for: "moot_memory_list")
        #expect(lists.count == 2)
        #expect(QueuedResponseProtocol.arguments(of: lists[0])["cursor"] == nil, "first page: no cursor")
        #expect(QueuedResponseProtocol.arguments(of: lists[1])["cursor"] as? String == fx.cursor,
                "second page sends page1's next_cursor")
        #expect(QueuedResponseProtocol.arguments(of: lists[1])["room"] == nil, "directory prefix: no room filter")

        let gets = QueuedResponseProtocol.requests(for: "moot_memory_get")
        let sizes = gets.map { (QueuedResponseProtocol.arguments(of: $0)["memory_ids"] as? [String])?.count ?? -1 }
        #expect(sizes == [50, 50, 50, 50, 7])
    }

    @Test("batch get: no request carries more than 50 ids and there are ceil(n/50) requests")
    func batchGetChunking() async throws {
        let fx = try pageFixtures()
        QueuedResponseProtocol.enqueue([(200, fx.page1), (200, fx.page2)] + (try makeGetFrames(rows: fx.rows)))
        let client = makeQueuedClient()

        _ = try await client.listMemories(locationPrefix: "harness-import/")

        let gets = QueuedResponseProtocol.requests(for: "moot_memory_get")
        let n = fx.rows.count
        #expect(gets.count == (n + 49) / 50)
        var covered: [String] = []
        for get in gets {
            let ids = QueuedResponseProtocol.arguments(of: get)["memory_ids"] as? [String] ?? []
            #expect(ids.count <= 50)
            #expect(ids.count > 0)
            #expect(Set(ids).count == ids.count, "no duplicate ids in a batch")
            #expect(QueuedResponseProtocol.arguments(of: get)["memory_id"] == nil, "memory_ids and memory_id are exclusive")
            covered += ids
        }
        #expect(covered == fx.rows.map(\.id), "every listed id is fetched exactly once, in order")
    }

    @Test("batch get consumes the recorded swift_memory_get_batch fixture (50 records)")
    func batchGetConsumesBatchFixture() async throws {
        let batch = try fixtureData("swift_memory_get_batch.json")
        let batchRecords = try fixtureDataObject(batch)["memories"] as? [[String: Any]] ?? []
        let ids = batchRecords.compactMap { $0["memory_id"] as? String }
        #expect(ids.count == 50)
        let rows: [[String: Any]] = ids.map { id in
            ["memory_id": id, "fetch": ["tool": "moot_memory_get", "arguments": ["memory_id": id]]]
        }
        QueuedResponseProtocol.enqueue([
            (200, try makeListFrame(rows: rows, hasMore: false, nextCursor: nil)),
            (200, batch),
        ])
        let client = makeQueuedClient()

        let records = try await client.listMemories(locationPrefix: "harness-import/bigslug/")

        #expect(records.count == 50)
        #expect(Set(records.map(\.id)) == Set(ids))
        #expect(records.allSatisfy { $0.location.hasPrefix("harness-import/bigslug/") }, "placement.room is the location")
        #expect(records.allSatisfy { !$0.isSuperseded && !$0.content.isEmpty })
        let gets = QueuedResponseProtocol.requests(for: "moot_memory_get")
        #expect(gets.count == 1)
        #expect(QueuedResponseProtocol.arguments(of: gets[0])["memory_ids"] as? [String] == ids)
    }

    @Test("listMemories: swift_memory_list fixture with a partial get answer refuses, naming the missing id")
    func listMemoriesFixturePartialGetRefuses() async throws {
        // The recorded list page names two ids; the recorded get answers one of them.
        // A batch that answers fewer records than asked is a refusal, never a short list.
        let list = try fixtureData("swift_memory_list.json")
        let get = try fixtureData("swift_memory_get.json")
        let listed = try pageRows(list).map(\.id)
        let answered = (try fixtureDataObject(get)["memories"] as? [[String: Any]] ?? [])
            .compactMap { $0["memory_id"] as? String }
        #expect(listed.count == 2 && answered.count == 1)
        QueuedResponseProtocol.enqueue([(200, list), (200, get)])
        let client = makeQueuedClient()

        do {
            _ = try await client.listMemories(locationPrefix: "harness-import/")
            Issue.record("expected DaemonError.refused(memory_not_found)")
        } catch DaemonError.refused(let code, let message) {
            #expect(code == "memory_not_found")
            let missing = listed.filter { !answered.contains($0) }
            #expect(missing.count == 1)
            #expect(message.contains(missing[0]), "the refusal names the missing id")
        }
        let gets = QueuedResponseProtocol.requests(for: "moot_memory_get")
        #expect(QueuedResponseProtocol.arguments(of: gets[0])["memory_ids"] as? [String] == listed)
    }

    @Test("getMemory consumes the recorded swift_memory_get fixture")
    func getMemoryConsumesFixture() async throws {
        QueuedResponseProtocol.enqueue([(200, try fixtureData("swift_memory_get.json"))])
        let client = makeQueuedClient()

        let record = try await client.getMemory(id: "84de1bc0-ee45-4054-9eb8-f308d938172b")

        #expect(record?.id == "84de1bc0-ee45-4054-9eb8-f308d938172b")
        #expect(record?.location == "harness-import/testslug/notes.md", "placement.room is the location")
        #expect(record?.content == "# Notes for testslug")
        #expect(record?.isSuperseded == false)
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime]
        #expect(record?.eventTime == fmt.date(from: "2026-09-09T00:01:00Z"))
        let gets = QueuedResponseProtocol.requests(for: "moot_memory_get")
        #expect(gets.count == 1)
        #expect(QueuedResponseProtocol.arguments(of: gets[0])["memory_id"] as? String == "84de1bc0-ee45-4054-9eb8-f308d938172b")
        #expect(QueuedResponseProtocol.arguments(of: gets[0])["memory_ids"] == nil)
    }
}
