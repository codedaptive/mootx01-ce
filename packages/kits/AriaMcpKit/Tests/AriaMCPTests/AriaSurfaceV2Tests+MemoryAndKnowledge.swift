// AriaSurfaceV2Tests+MemoryAndKnowledge.swift: typed memory and knowledge-journal verticals, their mutations, and the frozen write gate.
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
    @Test func typedMemoryVerticalFilesSearchesAndGetsWithoutLegacyDispatch() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let filed = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("ARIA v2 direct typed memory."),
                "subject": .string("ARIA v2 direct typed memory."),
                "location": .string("typed-memory-tests"),
                "wing": .string("ARIA V2 Memory List Tests"),
            ]))
        let memoryID = try #require(
            filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
        #expect(UUID(uuidString: memoryID) != nil)
        #expect(filed.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))

        let searched = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("direct typed memory"), "limit": .integer(5)]))
        #expect(searched.objectValue?["isError"] == .bool(false))
        #expect(searched.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))

        let fetched = try await dispatcher.dispatch(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(memoryID), "depth": .string("full")]))
        let memories = fetched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue
        #expect(memories?.first?.objectValue?["memory_id"] == .string(memoryID))
        #expect(memories?.first?.objectValue?["content"] == .string("ARIA v2 direct typed memory."))

        let secondFiled = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("ARIA v2 second direct typed memory."),
                "subject": .string("ARIA v2 second direct typed memory."),
                "location": .string("typed-memory-tests"),
                "wing": .string("ARIA V2 Memory List Tests"),
            ]))
        let secondMemoryID = try #require(
            secondFiled.objectValue?["structuredContent"]?.objectValue?["data"]?
                .objectValue?["memory_id"]?.stringValue)

        let listed = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object([
                "wing": .string("ARIA V2 Memory List Tests"),
                "limit": .integer(1),
            ]))
        let listedData = listed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let listedMemories = listedData?["memories"]?.arrayValue ?? []
        #expect(listed.objectValue?["isError"] == .bool(false))
        #expect(listedData?["revision"]?.stringValue?.count == 64)
        #expect(listedData?["has_more"] == .bool(true))
        let cursor = try #require(listedData?["next_cursor"]?.stringValue)

        let continued = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object([
                "wing": .string("ARIA V2 Memory List Tests"),
                "limit": .integer(1),
                "cursor": .string(cursor),
            ]))
        let continuedData = continued.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let continuedMemories = continuedData?["memories"]?.arrayValue ?? []
        #expect(continued.objectValue?["isError"] == .bool(false))
        #expect(continuedData?["revision"] == listedData?["revision"])
        #expect(continuedData?["has_more"] == .bool(false))
        let listedIDs = Set((listedMemories + continuedMemories).compactMap {
            $0.objectValue?["memory_id"]?.stringValue
        })
        #expect(listedIDs == Set([memoryID, secondMemoryID]))
        #expect((listedMemories + continuedMemories).allSatisfy { row in
            let listedID = row.objectValue?["memory_id"]?.stringValue
            return row.objectValue?["fetch"]?.objectValue?["arguments"]?
                .objectValue?["memory_id"]?.stringValue == listedID
        })
        #expect((listedMemories + continuedMemories).allSatisfy { row in
            Set(row.objectValue?.keys.map { $0 } ?? [])
                .isSubset(of: ["memory_id", "event_time", "subject", "score", "provenance", "context", "fetch"])
        })

        let help = try await dispatcher.dispatch(name: "moot_help", arguments: .object([:]))
        let helpOperations = help.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["operations"]?.arrayValue
        #expect(helpOperations?.count == ToolProjection.tools(environment: Self.pinnedEnvironment).count)
    }

    @Test func frozenV2MutationRefusesBeforeClockOrEstateWrite() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher(frozen: true)
        defer { Task { try? await kit.close(handle) } }
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("must not land"),
                "subject": .string("must not land"),
                "location": .string("frozen"),
            ]))
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("estate_frozen"))
        let firstClockSample = dispatcher.benchClock.now()
        #expect(firstClockSample == dispatcher.benchClock.pinnedBase)
    }

    @Test func selectedKnowledgeJournalFilesSearchesAndReadsWithoutLegacyDispatch() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let memory = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Source for the typed knowledge journal regression."),
                "subject": .string("Typed knowledge journal source."),
                "location": .string("typed-knowledge-journal-tests"),
            ]))
        let sourceID = try #require(
            memory.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)

        let filed = try await dispatcher.dispatch(
            name: "moot_file_fact",
            arguments: .object([
                "subject": .string("typed knowledge journal"),
                "predicate": .string("uses"),
                "object": .string("direct lower calls"),
                "source_memory_id": .string(sourceID),
            ]))
        let fact = filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(filed.objectValue?["isError"] == .bool(false))
        #expect(fact?["source_memory_id"] == nil)
        #expect(fact?["fact_id"]?.stringValue != nil)
        #expect(filed.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))

        let searched = try await dispatcher.dispatch(
            name: "moot_fact_search", arguments: .object(["query": .string("direct lower")]))
        let facts = searched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue
        #expect(facts?.contains { $0.objectValue?["source_memory_id"] == .string(sourceID) } == true)
        #expect(searched.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))

        let written = try await dispatcher.dispatch(
            name: "moot_write_journal",
            arguments: .object([
                "content": .string("Typed journal entry."),
                "tags": .string("aria-v2"),
            ]))
        #expect(written.objectValue?["isError"] == .bool(false))
        #expect(written.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))

        let journal = try await dispatcher.dispatch(
            name: "moot_read_journal", arguments: .object(["limit": .integer(10)]))
        let entries = journal.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["entries"]?.arrayValue
        #expect(entries?.contains { $0.objectValue?["entry"] == .string("Typed journal entry.") } == true)
        #expect(journal.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))
    }

    @Test func frozenKnowledgeJournalWritesRefuseBeforeLowerCalls() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher(frozen: true)
        defer { Task { try? await kit.close(handle) } }

        let requests: [(String, JSONValue)] = [
            ("moot_file_fact", .object([
                "subject": .string("blocked"), "predicate": .string("is"), "object": .string("blocked"),
            ])),
            ("moot_retire_fact", .object(["fact_id": .string(UUID().uuidString)])),
            ("moot_review_fact", .object(["fact_id": .string(UUID().uuidString), "decision": .string("accept")])),
            ("moot_write_journal", .object(["content": .string("blocked")])),
        ]
        for (name, arguments) in requests {
            let result = try await dispatcher.dispatch(name: name, arguments: arguments)
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("estate_frozen"))
        }
    }

    @Test func selectedMemoryMutationsUseTypedAdaptersAndFrozenGate() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let filed = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Mutation target."),
                "subject": .string("Mutation target."),
                "location": .string("typed-mutation-tests"),
            ]))
        let memoryID = try #require(
            filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)

        let confirmed = try await dispatcher.dispatch(
            name: "moot_confirm_memory", arguments: .object(["memory_id": .string(memoryID)]))
        let confirmedData = confirmed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(confirmedData == [:])
        #expect(confirmed.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))

        do {
            _ = try await dispatcher.dispatch(
                name: "moot_confirm_memory",
                arguments: .object(["memory_id": .string(memoryID), "unexpected": .bool(true)]))
            Issue.record("selected mutation accepted an unknown argument")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }

        let (frozen, frozenKit, frozenHandle) = try await makeDispatcher(frozen: true)
        defer { Task { try? await frozenKit.close(frozenHandle) } }
        let refused = try await frozen.dispatch(
            name: "moot_confirm_memory", arguments: .object(["memory_id": .string(UUID().uuidString)]))
        #expect(refused.objectValue?["isError"] == .bool(true))
        #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("estate_frozen"))
    }
}
