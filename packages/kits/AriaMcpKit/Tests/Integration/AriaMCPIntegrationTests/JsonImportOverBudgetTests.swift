// Integration: the kit's wing-lexicon budget is lowered to 8 with its test seam, so the
// import's real seed file of 9 rows into one wing is over it. Its Rust twin is in
// rust/tests/aria_v2_json_import_live_tests.rs, run by rust/tests/integration/main.rs.

import AriaMCPTestSupport
import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

@Suite("moot_json_import dispatch over budget", .scratchDirectory)
struct JsonImportOverBudgetTests {

    /// Provision a GLK estate and build a ToolDispatcher on its handle,
    /// with vault explicitly enabled so moot_json_import is routable.
    private func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "json-import-tool-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: "JsonImport Tool Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(
            kit: kit, handle: handle,
            environment: ["MOOTX01_VAULT": "1"])
        return (dispatcher, kit, handle)
    }

    private func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        return s
    }

    private func isError(of result: JSONValue) -> Bool {
        guard case let .object(obj) = result,
              case let .bool(flag)? = obj["isError"] else { return false }
        return flag
    }

    private func tempSeedFile(_ json: String) throws -> URL {
        let url = scratchURL("mcp-json-import", "json")
        try Data(json.utf8).write(to: url)
        return url
    }

    /// The kit's wing-lexicon budget is lowered to 8 with its test seam, so a
    /// seed of 9 records into one wing is over it. The rows commit, so the call
    /// succeeds with its id map whatever the derived-signal tail does: the
    /// wing is reported owed with its cause in an incomplete maintenance
    /// receipt. Wing LSA is disabled.
    @Test("an over-budget wing is reported owed and the import still succeeds")
    func overBudgetWingIsOwedAndImportSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        await kit.setWingLexiconBudgetForTests(8)
        let records = (0..<9).map { i in
            #"{"id": "record-\#(i)", "content": "ledger entry term\#(i) filed", "event_time": "2026-09-09T00:00:00Z", "wing": "archive", "room": "ledger"}"#
        }.joined(separator: ",")
        let url = try tempSeedFile(#"{"format_version": 1, "name": "over-budget-wing", "records": ["# + records + "]}")
        defer { try? FileManager.default.removeItem(at: url) }
        let result = try await dispatcher.dispatch(name: "moot_json_import",
            arguments: .object(["path": .string(url.path), "return_id_map": .bool(true)]))
        #expect(!isError(of: result), "rows committed, so the import succeeds: \(text(of: result))")
        guard case let .object(response) = result, case let .object(structured)? = response["structuredContent"],
              case let .object(data)? = structured["data"], case let .object(maintenance)? = data["maintenance"],
              case let .object(idMap)? = data["id_map"] else {
            Issue.record("receipt carries data, maintenance and the id map: \(result)"); return
        }
        #expect(data["drawers_written"] == .integer(9))
        #expect(idMap.count == 9)
        #expect(maintenance["completed"] == .bool(false))
        #expect(maintenance["touched_wing_count"] == .integer(1))
        guard case let .array(owed)? = maintenance["owed_signals"] else {
            Issue.record("owed signals listed: \(maintenance)"); return
        }
        let causes = owed.compactMap { entry -> String? in
            guard case let .object(o) = entry, case let .string(lane)? = o["lane"], case let .string(reason)? = o["reason"] else { return nil }
            return "\(lane):\(reason)"
        }
        #expect(causes.contains("lexicon:budgetExceeded"), "\(causes)")
        // Wing LSA is off (GeniusLocusKit.wingLSAEnabled): the tail never runs the lsa lane.
        #expect(!causes.contains { $0.hasPrefix("lsa:") }, "\(causes)")
        #expect(maintenance["owed_signal_count"] == .integer(Int64(owed.count)))
        #expect(maintenance["failure"] == nil, "the tail ran")
    }
}
