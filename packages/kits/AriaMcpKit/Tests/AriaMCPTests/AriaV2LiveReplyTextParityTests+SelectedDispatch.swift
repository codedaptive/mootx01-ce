// AriaV2LiveReplyTextParityTests+SelectedDispatch.swift: live replies through ToolDispatcher and tools/call over a real estate.

import ContextDistillLib
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension AriaV2LiveReplyTextParityTests {
    func selected(_ v: Vector) async throws -> JSONValue {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "live-text")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle: EstateHandle
        if v.variant == "populated" {
            let state = try await EstateDatabaseClassifier.classify(storage: storage)
            guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
            handle = try await kit.provision(newDatabase: newDatabase, storage: storage, owner: owner,
                params: EstateProvisionParams(estateName: "Live text", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
                embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        } else {
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
            handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        }
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: [BenchClock.envKey: "1970-01-01T00:00:00Z", "MOOTX01_VAULT": "1"])
        let root = ScratchDirectory.active.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        var args: [String: JSONValue] = [:]
        switch v.tool {
        case "moot_reindex":
            if v.variant == "populated" {
                for index in 0..<3 {
                    _ = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                        "content": .string("Harbour ferry navigation timetable passage \(index)."), "subject": .string("Harbour \(index)"), "location": .string("Inbox"), "impatient": .bool(true)]))
                }
            }
        case "moot_recall_distilled", "moot_recall_vague", "moot_recall_walk":
            args = ["query": .string(try #require(v.query)), "limit": .integer(3)]
            if v.variant != "echo_absent" { args["echo_query"] = .bool(v.variant != "echo_false") }
            let server = ARIA_MCPDispatcher(info: .init(name: "live-text", version: "test"), tooling: dispatcher)
            let reply = try #require(await server.handle(JSONRPCRequest(id: .integer(1), method: "tools/call",
                params: .object(["name": .string(v.tool), "arguments": .object(args)]))))
            guard case .result(let result) = reply.payload else {
                Issue.record("\(v.id): tools/call refused: \(reply.payload)")
                throw LiveTextError.unknownCase(v.id)
            }
            return result
        case "moot_palace_import": args["palace_path"] = .string(root.path)
        case "moot_json_import":
            let seed = root.appendingPathComponent("seed.json")
            let json = v.variant == "populated"
                ? #"{"format_version":1,"name":"three","records":[{"id":"one","content":"Harbour ferry navigation timetable one.","event_time":"1970-01-01T00:00:00Z","room":"Inbox","exportability":"public"},{"id":"two","content":"Harbour ferry navigation timetable two.","event_time":"1970-01-01T00:00:00Z","room":"Inbox","exportability":"public"},{"id":"three","content":"Harbour ferry navigation timetable three.","event_time":"1970-01-01T00:00:00Z","room":"Inbox","exportability":"public"}]}"#
                : #"{"format_version":1,"name":"empty","records":[]}"#
            try Data(json.utf8).write(to: seed)
            args["path"] = .string(seed.path)
        case "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats":
            let filing: [String: JSONValue] = ["name": .string("fixture"), "location": .string("Inbox"), "columns": .array([.object(["name": .string("value"), "type": .string("int")])]), "rows": .array([.object(["value": .integer(1)])])]
            if v.tool == "moot_file_dataset" { args = filing }
            else {
                let filed = try await dispatcher.dispatch(name: "moot_file_dataset", arguments: .object(filing))
                let id = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["dataset_id"]?.stringValue)
                args["dataset_id"] = .string(id)
            }
        case "moot_memory_list":
            args["wing"] = .string("Agentic Memory")
            let count = v.variant == "page" ? 2 : (v.variant == "one" ? 1 : 0)
            for index in 0..<count {
                _ = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                    "content": .string("Content \(index)"), "subject": .string("Subject \(index)"), "location": .string("Inbox"), "impatient": .bool(true)]))
            }
            if v.variant == "page" { args["limit"] = .integer(1) }
        case "moot_vault_status", "moot_vault_reconcile", "moot_vault_import", "moot_vault_export":
            args["vaultPath"] = .string(root.path)
            if v.tool == "moot_vault_reconcile" {
                try VaultExportManifest.merge([:], stampedAt: Date(timeIntervalSince1970: 0), vaultURL: root)
                args["apply"] = .bool(v.variant == "applied")
            }
        default: throw LiveTextError.unknownCase(v.id)
        }
        let result = try await dispatcher.dispatch(name: v.tool, arguments: .object(args))
        if v.tool == "moot_vault_import" || v.tool == "moot_vault_export" {
            let id = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["job_id"]?.stringValue)
            var terminal = false
            for _ in 0..<200 {
                let poll = try await dispatcher.dispatch(name: "moot_vault_job", arguments: .object(["job_id": .string(id)]))
                let status = poll.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["status"]?.stringValue
                if status == "complete" || status == "failed" { terminal = true; break }
                try await Task.sleep(for: .milliseconds(10))
            }
            try #require(terminal, "Launched jobs must finish before their scratch vault is removed")
        }
        if v.tool == "moot_memory_list" && v.variant == "page" {
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            #expect(data["next_cursor"]?.stringValue != nil)
        }
        return result
    }
}
