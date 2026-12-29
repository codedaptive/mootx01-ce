import Foundation

// PalaceDriftDetector.swift — detects MemPalace MCP surface drift at pump start.
// The orchestrator calls `tools/list` and diffs the live tool surface against the
// manifest of tools and args the pump was written for. If a tool was renamed, a
// required argument removed, or a new required argument added that the pump does
// not send, the pump halts with a precise diff rather than writing garbage.
//
// The manifest covers the subset the pump drives across all four nouns: drawer,
// tunnel, KG fact, and diary entry write and verify tools. Only NAME presence and
// REQUIRED-ARG presence are asserted, the two shape facts a faithful write depends
// on. The full schema is not asserted: optional args may be added freely.

/// Diffs the live MemPalace tool surface against the pump's expected manifest.
/// Pure and deterministic — the orchestrator does the `tools/list` I/O and
/// hands the parsed shapes here. No instances.
public enum PalaceDriftDetector {

    /// The manifest the pump is written against: every tool the canonical
    /// four-noun pump drives and the arg facts a faithful call depends on.
    /// Verified against the live mempalace-mcp surface (v3.3.3).
    ///
    /// Write tools (one per noun):
    ///   - `add_drawer` requires wing+room+content (optional source_file,
    ///     added_by).
    ///   - `create_tunnel` requires the four endpoint wing/room args (optional
    ///     drawer-id endpoints + label).
    ///   - `kg_add` requires subject+predicate+object (optional valid_from,
    ///     source_closet — the unbounded field the lossless envelope rides).
    ///   - `diary_write` requires agent_name+entry (optional topic, wing).
    /// Read / verify tools:
    ///   - `get_drawer` requires drawer_id (drawer round-trip by id).
    ///   - `list_tunnels` requires nothing (tunnel verify by listing a wing).
    ///   - `kg_query` requires entity (KG-fact verify by querying the subject).
    ///   - `diary_read` requires agent_name (diary verify by reading the agent).
    ///   - `list_drawers` / `search` are drawer enumeration surfaces.
    public static let expectedManifest: [PalaceExpectedTool] = [
        // --- write tools, one per noun ---
        PalaceExpectedTool(
            name: "mempalace_add_drawer",
            requiredArgs: ["wing", "room", "content"],
            suppliedArgs: ["wing", "room", "content", "source_file", "added_by"]
        ),
        PalaceExpectedTool(
            name: "mempalace_create_tunnel",
            requiredArgs: ["source_wing", "source_room", "target_wing", "target_room"],
            suppliedArgs: ["source_wing", "source_room", "target_wing", "target_room",
                           "source_drawer_id", "target_drawer_id", "label"]
        ),
        PalaceExpectedTool(
            name: "mempalace_kg_add",
            requiredArgs: ["subject", "predicate", "object"],
            suppliedArgs: ["subject", "predicate", "object", "valid_from", "source_closet"]
        ),
        PalaceExpectedTool(
            name: "mempalace_diary_write",
            requiredArgs: ["agent_name", "entry"],
            suppliedArgs: ["agent_name", "entry", "topic", "wing"]
        ),
        // --- read / verify tools ---
        PalaceExpectedTool(
            name: "mempalace_get_drawer",
            requiredArgs: ["drawer_id"],
            suppliedArgs: ["drawer_id"]
        ),
        PalaceExpectedTool(
            name: "mempalace_list_tunnels",
            requiredArgs: [],
            suppliedArgs: ["wing", "room", "limit", "offset"]
        ),
        PalaceExpectedTool(
            name: "mempalace_kg_query",
            requiredArgs: ["entity"],
            suppliedArgs: ["entity", "limit"]
        ),
        PalaceExpectedTool(
            name: "mempalace_diary_read",
            requiredArgs: ["agent_name"],
            suppliedArgs: ["agent_name", "topic", "limit"]
        ),
        PalaceExpectedTool(
            name: "mempalace_list_drawers",
            requiredArgs: [],
            suppliedArgs: ["wing", "room", "limit", "offset"]
        ),
        PalaceExpectedTool(
            name: "mempalace_search",
            requiredArgs: ["query"],
            suppliedArgs: ["query", "limit", "wing", "room", "max_distance", "context"]
        ),
    ]

    /// Diff the live tools against an expected manifest. Returns every
    /// finding, in a deterministic order (manifest order, then arg name).
    /// An empty result means the live surface satisfies the pump's
    /// assumptions and it is safe to write.
    ///
    /// - Parameters:
    ///   - live: the parsed live tools from `tools/list`.
    ///   - expected: the manifest to assert (defaults to
    ///     ``expectedManifest``).
    /// - Returns: the drift findings, empty when there is no breaking drift.
    public static func diff(
        live: [PalaceLiveTool],
        expected: [PalaceExpectedTool] = expectedManifest
    ) -> [PalaceDriftFinding] {
        var findings: [PalaceDriftFinding] = []
        let liveByName = Dictionary(uniqueKeysWithValues: live.map { ($0.name, $0) })
        for tool in expected {
            guard let liveTool = liveByName[tool.name] else {
                findings.append(.toolMissing(name: tool.name))
                continue
            }
            // A required arg the pump depends on must still be required.
            for arg in tool.requiredArgs.sorted() where !liveTool.requiredArgs.contains(arg) {
                findings.append(.requiredArgRemoved(tool: tool.name, arg: arg))
            }
            // A live required arg the pump cannot supply is breaking.
            for arg in liveTool.requiredArgs.sorted() where !tool.suppliedArgs.contains(arg) {
                findings.append(.newRequiredArgUnsupplied(tool: tool.name, arg: arg))
            }
        }
        return findings
    }
}
