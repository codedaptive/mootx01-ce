import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

@Suite struct FirstPartyFrozenPostureTests {
    private static let observation = "frozen unique search observation"

    private func fixture() async throws -> FirstPartyEstateFixture {
        try await FirstPartyEstateFixture.open(owner: "frozen-tests", posture: .frozen, content: Self.observation, captures: 2)
    }

    private static let messages: [String: String] = [
        "moot_file_memory": "estate is frozen (serve --frozen): moot_file_memory is a mutating tool and was refused",
        "moot_update_memory": "estate is frozen (serve --frozen): moot_update_memory is a mutating tool and was refused",
        "moot_withdraw_memory": "estate is frozen (serve --frozen): moot_withdraw_memory is a mutating tool and was refused",
        "moot_erase_memory": "estate is frozen (serve --frozen): moot_erase_memory is a mutating tool and was refused",
        "moot_confirm_memory": "estate is frozen (serve --frozen): moot_confirm_memory is a mutating tool and was refused",
        "moot_move_memory": "estate is frozen (serve --frozen): moot_move_memory is a mutating tool and was refused",
        "moot_link_memories": "estate is frozen (serve --frozen): moot_link_memories is a mutating tool and was refused",
        "moot_review_tunnel": "estate is frozen (serve --frozen): moot_review_tunnel is a mutating tool and was refused",
        "moot_file_fact": "estate is frozen (serve --frozen): moot_file_fact is a mutating tool and was refused",
        "moot_retire_fact": "estate is frozen (serve --frozen): moot_retire_fact is a mutating tool and was refused",
        "moot_review_fact": "estate is frozen (serve --frozen): moot_review_fact is a mutating tool and was refused",
    ]

    @Test(arguments: FirstPartyProviderCatalog.registry.operations.map(\.publicName))
    func firstPartyFrozenRefusesTheRefusedSet(name: String) async throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_v2_frozen_refusal_calls.json").standardizedFileURL
        let vectors = try JSONValue.parse(Data(contentsOf: url)).objectValue
        let calls = try #require(vectors?["calls"]?.arrayValue) + #require(vectors?["read_calls"]?.arrayValue)
        let names = Set(FirstPartyProviderCatalog.registry.operations.map(\.publicName))
        #expect(names.intersection(ToolMutationInventory.frozenRefusedTools) == Set(Self.messages.keys))
        #expect(calls.filter { names.contains($0.objectValue?["tool"]?.stringValue ?? "") }.count == names.count)
        let vector = try #require(calls.first { $0.objectValue?["tool"]?.stringValue == name })
        var arguments = try #require(vector.objectValue?["arguments"]?.objectValue)
        let f = try await fixture()
        for (key, value) in arguments {
            if value == .string("00000000-0000-4000-8000-000000000001") { arguments[key] = .string(f.drawerIDs[0]) }
            if value == .string("00000000-0000-4000-8000-000000000002") { arguments[key] = .string(f.drawerIDs[1]) }
        }
        try FirstPartyProviderCatalog.validateArguments(name: name, arguments: arguments)
        let tables = ["drawers", "kg_facts", "tunnels"]
        var before: [[ [String: TypedValue] ]] = []
        if Self.messages[name] != nil {
            for table in tables { before.append(try await f.storage.rowStore.query(table: table, where: nil).map(\.values)) }
        }
        let result = try await f.provider.dispatchFirstPartyProviderTool(name: name, arguments: .object(arguments), context: f.call)
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        if let message = Self.messages[name] {
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(error?["code"] == .string("estate_frozen"))
            #expect(error?["message"] == .string(message))
            #expect(error?["retryable"] == .bool(false))
            for (index, table) in tables.enumerated() {
                #expect(try await f.storage.rowStore.query(table: table, where: nil).map(\.values) == before[index])
            }
        } else {
            #expect(error?["code"] != .string("estate_frozen"))
        }
    }

    @Test func firstPartyFrozenSearchWritesNoRecallTrace() async throws {
        let f = try await fixture()
        let before = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        let result = try await f.provider.dispatchFirstPartyProviderTool(name: "moot_memory_search", arguments: .object([
            "query": .string(Self.observation),
        ]), context: f.call)
        #expect(result.objectValue?["isError"] == .bool(false))
        let results = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        #expect(results.contains { $0.objectValue?["memory_id"]?.stringValue?.lowercased() == f.drawerIDs[0].lowercased() })
        let after = try await f.kit.recentRecallTraces(in: f.handle, since: f.since, now: Date().addingTimeInterval(60))
        #expect(after.map(\.id).sorted() == before.map(\.id).sorted())
    }
}
