// ToolMutationInventoryTests.swift: ToolMutationInventory names only reachable tools, refuses the writers, and puts every reachable tool (under every opt-in flag combination) in exactly one of the read set, the refused set, or the command-classified set.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import AriaMCP

@Suite("ToolMutationInventory")
struct ToolMutationInventoryTests {

    /// Every tool name a serve launched with `environment` can dispatch: the
    /// advertised projection.
    private func reachable(_ environment: [String: String]) -> Set<String> {
        Set(ToolProjection.tools(environment: environment).map(\.name))
    }

    /// Every flag combination a serve can be launched with.
    private static let flagCombinations: [[String: String]] = {
        var combinations: [[String: String]] = []
        for vault in ["1", "0"] {
            for memory in ["0", "1"] {
                combinations.append(["MOOTX01_VAULT": vault, "MOOTX01_MEMORY_TOOL": memory])
            }
        }
        return combinations
    }()

    /// Every opt-in on: the widest surface a serve can dispatch.
    private static let widest = ["MOOTX01_VAULT": "1", "MOOTX01_MEMORY_TOOL": "1"]

    /// Every name in the inventory must be a tool a serve can really
    /// dispatch; a renamed or retired tool must fail here, not silently stop
    /// being refused (or stop being allowed).
    @Test func inventoryNamesOnlyReachableTools() {
        let real = reachable(Self.widest)
        let classified = ToolMutationInventory.frozenReadTools
            .union(ToolMutationInventory.frozenRefusedTools)
            .union(ToolMutationInventory.commandClassifiedTools)
        let stale = classified.subtracting(real)
        #expect(stale.isEmpty, "inventory names tool(s) no serve can dispatch: \(stale.sorted())")
    }

    /// The structural guarantee: a tool a frozen serve can dispatch is in
    /// exactly one of the read set, the refused set, or the command-classified
    /// set, under every opt-in flag combination. A new tool in none of them
    /// fails here with its name.
    @Test func everyReachableToolIsInExactlyOneFrozenSet() {
        for environment in Self.flagCombinations {
            for name in reachable(environment).sorted() {
                let buckets = [
                    ToolMutationInventory.frozenReadTools.contains(name),
                    ToolMutationInventory.frozenRefusedTools.contains(name),
                    ToolMutationInventory.commandClassifiedTools.contains(name),
                ].filter { $0 }.count
                #expect(buckets == 1,
                        "\(name) is in \(buckets) frozen sets under \(environment); every reachable tool must be in exactly one of frozenReadTools / frozenRefusedTools / commandClassifiedTools")
            }
        }
    }

    @Test func writersAreRefusedAndReadersAreNot() {
        let refused = ToolMutationInventory.frozenRefusedTools
        for tool in ["moot_file_memory", "moot_update_memory", "moot_erase_memory",
                     "moot_dream", "moot_json_import", "moot_file_fact"] {
            #expect(refused.contains(tool), "\(tool) must be refused when frozen")
        }
        for tool in ["moot_memory_search", "moot_estate_status", "moot_memory_get", "moot_recall_precise",
                     "moot_lens_concepts", "moot_estate_ping", "moot_drain_status", "moot_dataset_query"] {
            #expect(!refused.contains(tool), "\(tool) is a read and must stay callable when frozen")
            #expect(ToolMutationInventory.frozenReadTools.contains(tool),
                    "\(tool) is a read and must be in the explicit read set")
        }
        // The three sets are disjoint: a tool has exactly one tier.
        #expect(ToolMutationInventory.additiveWriteTools.isDisjoint(with: ToolMutationInventory.mutationTools))
        #expect(ToolMutationInventory.mutationTools.isDisjoint(with: ToolMutationInventory.destructiveTools))
        #expect(ToolMutationInventory.additiveWriteTools.isDisjoint(with: ToolMutationInventory.destructiveTools))
    }

    @Test func memoryIsCommandClassifiedWithViewAsItsOnlyRead() {
        #expect(ToolMutationInventory.frozenReadCommands["memory"] == ["view"])
        #expect(ToolMutationInventory.commandClassifiedTools == ["memory"])
        #expect(!ToolMutationInventory.frozenRefusedTools.contains("memory"),
                "memory is classified by command, never by name")
        #expect(!ToolMutationInventory.frozenReadTools.contains("memory"))
    }
}
