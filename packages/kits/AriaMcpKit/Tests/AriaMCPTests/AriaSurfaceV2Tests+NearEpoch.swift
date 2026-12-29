// AriaSurfaceV2Tests+NearEpoch.swift: memory reads and anchored fact sources keep near-epoch milliseconds from the shared fixture.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

extension AriaSurfaceV2Tests {
    /// One row of the shared fixture `Tests/Conformance/aria_drawer_milliseconds.json`,
    /// which both ports read. `eventTime` is the instant a caller files, `storedMillis`
    /// the epoch millisecond the estate keeps for it, and `expected` the text a read renders.
    private struct NearEpochVector {
        let name: String
        let eventTime: String
        let storedMillis: Int64
        let expected: String
    }

    private func nearEpochVectors() throws -> [NearEpochVector] {
        let fixture = try JSONValue.parse(Data(contentsOf: URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/aria_drawer_milliseconds.json")))
        var vectors: [NearEpochVector] = []
        for item in try #require(fixture.objectValue?["vectors"]?.arrayValue) {
            let object = try #require(item.objectValue)
            let vector = NearEpochVector(
                name: try #require(object["name"]?.stringValue),
                eventTime: try #require(object["event_time"]?.stringValue),
                storedMillis: try #require(object["stored_event_time_millis"]?.integerValue),
                expected: try #require(object["expected_event_time"]?.stringValue))
            // The fixture is self-consistent: its instant under the caller accept set is its stored millisecond.
            #expect(AriaV2Instant.millis(vector.eventTime, fraction: false) == vector.storedMillis, "\(vector.name)")
            vectors.append(vector)
        }
        #expect(vectors.map(\.name) == ["positive_near_epoch", "negative_near_epoch"])
        return vectors
    }

    @Test func selectedMemoryReadsPreserveNearEpochMilliseconds() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Each vector is filed through the selected moot_file_memory path with its ISO event_time.
        var filed: [(vector: NearEpochVector, id: String)] = []
        for vector in try nearEpochVectors() {
            let result = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                "content": .string("Near epoch memory probe, \(vector.name)."),
                "subject": .string("Near epoch memory probe, \(vector.name)."),
                "location": .string("near-epoch-tests"),
                "wing": .string("Near Epoch Tests"),
                "event_time": .string(vector.eventTime),
                "impatient": .bool(true),
            ]))
            #expect(result.objectValue?["isError"] == .bool(false), "\(vector.name): filing must succeed: \(result)")
            let id = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
            filed.append((vector, id))
        }
        let expectedTimes = Dictionary(uniqueKeysWithValues: filed.map { ($0.id, $0.vector.expected) })

        for (vector, id) in filed {
            // The stored Drawer keeps the millisecond as a typed Date: +1 s and -1 s at the two vectors.
            let rowID = try #require(UUID(uuidString: id)).uuidString
            let drawer = try #require(try await kit.drawerById(in: handle, rowID: rowID))
            #expect(drawer.eventTime == Date(timeIntervalSince1970: Double(vector.storedMillis) / 1000), "\(vector.name)")

            let fetched = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
                "memory_id": .string(id), "depth": .string("full"),
            ]))
            let memory = fetched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue
            #expect(memory?["memory_id"] == .string(id), "\(vector.name)")
            #expect(memory?["event_time"] == .string(vector.expected), "\(vector.name)")
            // Compare filed_at with the stored drawer's dispatch-time filing instant.
            #expect(memory?["filed_at"] == .string(ISO8601DateFormatter().string(from: drawer.filedAt)), "\(vector.name)")
        }

        // moot_memory_list is newest first at the stored millisecond: +1000 ms lists before -1000 ms.
        let listed = try await dispatcher.dispatch(name: "moot_memory_list", arguments: .object([
            "wing": .string("Near Epoch Tests"),
        ]))
        let listedRows = listed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue ?? []
        let listedIDs = listedRows.compactMap { $0.objectValue?["memory_id"]?.stringValue }
        let newestFirst = filed.sorted { $0.vector.storedMillis > $1.vector.storedMillis }.map(\.id)
        #expect(listedIDs == newestFirst)
        for row in listedRows {
            let rowID = row.objectValue?["memory_id"]?.stringValue ?? ""
            #expect(row.objectValue?["event_time"]?.stringValue == expectedTimes[rowID])
        }

        let searched = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("near epoch memory probe"), "limit": .integer(10),
        ]))
        let hits = searched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue ?? []
        let hitIDs = Set(hits.compactMap { $0.objectValue?["memory_id"]?.stringValue })
        #expect(hits.count == filed.count)
        #expect(hitIDs == Set(filed.map(\.id)))
        for hit in hits {
            let hitID = hit.objectValue?["memory_id"]?.stringValue ?? ""
            #expect(hit.objectValue?["event_time"]?.stringValue == expectedTimes[hitID])
        }
    }

    @Test func selectedAnchoredFactSourcesPreserveNearEpochMilliseconds() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Each anchored fact's source is filed through the selected moot_file_memory path
        // with the vector's event_time, and the fact is then filed against that source.
        var sources: [(vector: NearEpochVector, id: String)] = []
        for vector in try nearEpochVectors() {
            let memory = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                "content": .string("Near epoch fact source, \(vector.name)."),
                "subject": .string("Near epoch fact source, \(vector.name)."),
                "location": .string("near-epoch-tests"),
                "wing": .string("Near Epoch Tests"),
                "event_time": .string(vector.eventTime),
                "impatient": .bool(true),
            ]))
            #expect(memory.objectValue?["isError"] == .bool(false), "\(vector.name): filing must succeed: \(memory)")
            let sourceID = try #require(memory.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
            let filed = try await dispatcher.dispatch(name: "moot_file_fact", arguments: .object([
                "subject": .string("near epoch fact, \(vector.name)"),
                "predicate": .string("is"),
                "object": .string("the source memory for \(vector.name)"),
                "source_memory_id": .string(sourceID),
            ]))
            #expect(filed.objectValue?["isError"] == .bool(false), "\(vector.name): the fact must file: \(filed)")
            sources.append((vector, sourceID))
        }

        // A plain moot_fact_search hydrates each fact's source drawer; the flat source_event_time
        // is that drawer's typed eventTime rendered back at its stored millisecond.
        let searched = try await dispatcher.dispatch(name: "moot_fact_search", arguments: .object([
            "query": .string("near epoch fact"),
        ]))
        let facts = searched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue ?? []
        #expect(facts.count == sources.count)
        for (vector, sourceID) in sources {
            let fact = try #require(facts.first(where: { $0.objectValue?["source_memory_id"] == .string(sourceID) })?.objectValue)
            #expect(fact["source_memory_id"] == .string(sourceID), "\(vector.name)")
            #expect(fact["source_event_time"] == .string(vector.expected), "\(vector.name)")
        }
    }
}
