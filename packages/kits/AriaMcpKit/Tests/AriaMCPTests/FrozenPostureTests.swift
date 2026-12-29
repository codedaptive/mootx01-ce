// FrozenPostureTests.swift: the frozen refusal set at the dispatcher equals the mutation inventory, and the catalog annotations and effects follow the same table.
//
// Other frozen-posture suites beside this file include
// EstatePostureResolutionTests.swift, ToolMutationInventoryTests.swift,
// FrozenDispatcherTests.swift, EstatePosture+FrozenRefusalTests.swift,
// EstatePosture+FrozenHTTPRefusalLineTests.swift and
// EstatePosture+RecallOriginTests.swift.
// AdvisoryFieldForwardingTests.swift, also beside it, covers the advisory
// fields on the copy methods.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// The set of tools a frozen serve refuses is the mutation inventory's refused
/// set, observed at the dispatcher. The gate reads the inventory by tool name
/// and never the typed effect. The catalog reads the same table: a refused tool
/// is advertised `readOnlyHint: false` and typed `write`, so a client that
/// auto-approves read-only tools prompts for every tool the inventory lists
/// (`moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export`
/// included).
///
/// The shared fixture `Tests/Conformance/aria_v2_frozen_refusal_calls.json`
/// holds one decodable call per refused tool and per read tool; the gate runs
/// after decode, so a call reaches it only with arguments that decode.
@Suite("Frozen refusal set equals the mutation inventory", .serialized)
struct FrozenRefusalSetTests {

    /// Vault on, memory adapter off: `memory` is command-classified and has
    /// its own per-command tests (FrozenDispatcherTests.frozenMemoryToolIsViewOnly).
    private static let environment = ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "0"]

    private func frozenDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "frozen-refusal-set")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle, environment: Self.environment, posture: .frozen)
    }

    private func fixtureCalls(_ key: String = "calls") throws -> [(tool: String, arguments: JSONValue)] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_frozen_refusal_calls.json")
            .standardizedFileURL
        let fixture = try JSONValue.parse(Data(contentsOf: url))
        return (fixture.objectValue?[key]?.arrayValue ?? []).compactMap { call in
            guard let tool = call.objectValue?["tool"]?.stringValue,
                  let arguments = call.objectValue?["arguments"] else { return nil }
            return (tool, arguments)
        }
    }

    private func refusalCode(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
    }

    @Test("the fixture names exactly the inventory's refused set")
    func fixtureNamesTheRefusedSet() throws {
        let tools = try fixtureCalls().map(\.tool)
        #expect(tools.count == Set(tools).count, "fixture repeats a tool")
        #expect(Set(tools) == ToolMutationInventory.frozenRefusedTools,
                "fixture and inventory differ: \(Set(tools).symmetricDifference(ToolMutationInventory.frozenRefusedTools).sorted())")
    }

    @Test("a frozen serve refuses every tool in the inventory's refused set")
    func everyInventoryToolIsRefused() async throws {
        let dispatcher = try await frozenDispatcher()
        for (tool, arguments) in try fixtureCalls() {
            do {
                let result = try await dispatcher.dispatch(name: tool, arguments: arguments)
                #expect(refusalCode(result) == .string("estate_frozen"), "\(tool) was answered on a frozen serve: \(result)")
            } catch {
                Issue.record("\(tool) fixture arguments must decode: \(error)")
            }
        }
    }

    @Test("the fixture's read calls name exactly the frozen read set")
    func fixtureNamesTheReadSet() throws {
        let tools = try fixtureCalls("read_calls").map(\.tool)
        #expect(tools.count == Set(tools).count, "fixture repeats a tool")
        #expect(Set(tools) == ToolMutationInventory.frozenReadTools,
                "fixture and read set differ: \(Set(tools).symmetricDifference(ToolMutationInventory.frozenReadTools).sorted())")
    }

    @Test("readOnlyHint is true exactly for the inventory's read set, and every refused tool is typed write")
    func readOnlyHintFollowsTheInventory() throws {
        let tools = ToolProjection.tools(environment: Self.environment)
        let hinted = Set(tools.filter {
            $0.annotations?.objectValue?["readOnlyHint"] == .bool(true)
        }.map(\.name))
        let unhinted = Set(tools.filter {
            $0.annotations?.objectValue?["readOnlyHint"] == .bool(false)
        }.map(\.name))
        let readSet = Set(try fixtureCalls("read_calls").map(\.tool))
        let refusedSet = Set(try fixtureCalls().map(\.tool))
        #expect(hinted == readSet,
                "read-only hint and read set differ: \(hinted.symmetricDifference(readSet).sorted())")
        #expect(unhinted == refusedSet,
                "hint false and refused set differ: \(unhinted.symmetricDifference(refusedSet).sorted())")
        #expect(hinted.count + unhinted.count == tools.count, "a tool carries no boolean readOnlyHint")

        // The digest hashes the effect, not the annotations, so the effect must
        // agree with the inventory for the digest to move when the table does.
        let registry = AriaV2SelectedCatalog.registry(environment: Self.environment)
        let writes = Set(registry.operations.filter { $0.effect == .write }.map(\.publicName))
        #expect(writes == ToolMutationInventory.frozenRefusedTools,
                "write effect and refused set differ: \(writes.symmetricDifference(ToolMutationInventory.frozenRefusedTools).sorted())")

        // destructiveHint keeps its effect rule: true for the
        // three tools the inventory moved to write, though none deletes.
        for name in ["moot_vault_export", "moot_migration_run", "moot_hunt_contradictions"] {
            let tool = tools.first { $0.name == name }
            #expect(tool?.annotations?.objectValue?["destructiveHint"] == .bool(true), "\(name) destructiveHint")
        }
    }

    @Test("first-party readOnlyHint is true exactly for the tools the inventory does not refuse")
    func firstPartyReadOnlyHintFollowsTheInventory() {
        for tool in FirstPartyProviderCatalog.projectedTools {
            let readOnly = !ToolMutationInventory.frozenRefusedTools.contains(tool.name)
            #expect(tool.annotations?.objectValue?["readOnlyHint"] == .bool(readOnly), "\(tool.name)")
        }
    }

    @Test("the memory adapter carries no annotations, so the MCP defaults apply (read-only false)")
    func memoryAdapterHasNoAnnotations() {
        let tools = ToolProjection.tools(environment: ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "1"])
        let memory = tools.first { $0.name == "memory" }
        #expect(memory != nil, "MOOTX01_MEMORY_TOOL=1 lists the memory adapter")
        #expect(memory?.annotations == nil, "memory annotations: \(String(describing: memory?.annotations))")
    }

    @Test("a frozen serve refuses no tool outside the inventory's refused set")
    func noOtherToolIsRefused() async throws {
        // Every read tool, with arguments that decode, reaches the gate and is
        // let through. With the completeness test (every reachable tool is in
        // exactly one frozen set) this covers every tool outside the refused
        // set except command-classified `memory`, tested per command in FrozenDispatcherTests.
        let dispatcher = try await frozenDispatcher()
        for (tool, arguments) in try fixtureCalls("read_calls") {
            do {
                let result = try await dispatcher.dispatch(name: tool, arguments: arguments)
                #expect(refusalCode(result) != .string("estate_frozen"), "\(tool) is not in the inventory but was refused")
            } catch {
                Issue.record("\(tool) fixture arguments must decode: \(error)")
            }
        }
    }
}
