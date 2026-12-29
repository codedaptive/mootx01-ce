// PermissionsWriter.swift
//
// Writes ARIA tool permissions into ~/.claude/settings.json under the
// `permissions` object. Two modes:
//
//   - Tiered (the install DEFAULT): each tool is classified into
//     `permissions.allow` / `permissions.ask` / `permissions.deny` by what it
//     can do (MOOTX01_CLI_SPEC § 5.24) — reads, additive writes and memory
//     edits are allowed, other changes to existing state ask, destructive
//     purges are denied. Without this a fresh install leaves every tool
//     unapproved and "nothing works" out of the box.
//   - Allow-all (`--grant-permissions`): every tool into `permissions.allow`,
//     for users who explicitly opt in to full auto-approval.
//
// Schema confirmed against the live Claude Code settings format
// the keys are `permissions.allow` / `.ask` /
// `.deny` (nested under a `permissions` object), NOT top-level `allowedTools`.
//
// Each tool name takes the MCP prefix form: `mcp__mootx01__<tool_name>`,
// e.g. `mcp__mootx01__moot_memory_search`. Claude Code ALSO routes calls made
// through the installed plugin under a second, distinct namespace:
// `mcp__plugin_mootx01_memory__<tool_name>` (the plugin registers
// its server under the key `"memory"`, giving the concrete prefix
// `mcp__plugin_mootx01_memory__`). A rule written for only one namespace
// matches zero calls made through the other connection — the defect behind "moot is
// unusable from permission prompts": BOTH
// namespaces must carry every tier entry, or whichever connection Claude
// Code is actually using for a given call prompts (or is silently absent
// from `allow`) regardless of what the OTHER namespace's entry says.
//
// Tool names are INJECTED by the caller: the CLI derives them from the linked
// AriaMCP ToolProjection at runtime, so the list tracks the live tool surface.
// The TIER tables (PermissionsWriter+Classify.swift) are a deliberate,
// different kind of name table: they classify by verb semantics (read /
// additive-write / allowed memory edit / other mutation / destructive), which cannot be inferred from a
// generic pattern the way "ends in _status" can — see `classify`'s doc
// comment for why this one is intentionally exhaustive-by-name.
//
// The two prefixes address ONE capability, so a tier placed under either
// binds the other: `mergeTiered` gives an absent entry its twin's tier
// (most restrictive wins on disagreement) rather than the classifier
// default. Backfilling at the default instead would let a `deny` under one
// namespace be bypassed by an `allow` under the other. See its doc comment.
//
// All merges are additive and idempotent: entries the user already has (in
// ANY tier) are preserved and never duplicated or moved — EXCEPT for the
// migration pass (`migrateTiers`, run at install and upgrade time), which
// moves an existing `ask` entry onto the current default (so an `ask` for a
// tool that now classifies `allow` is loosened) and never moves an `allow`
// or `deny` entry: an allow grant, the user's or an earlier install's,
// outranks a later default, and so does a deny (see its doc comment).

import Foundation
import AriaMCP

/// Manages the Claude Code permissions lists for ARIA tools.
public enum PermissionsWriter {

    // MARK: - Prefixing

    /// The MCP tool prefix for this server in Claude Code settings, for the
    /// direct (non-plugin) connection.
    public static let mcpPrefix = "mcp__mootx01__"

    /// The MCP tool prefix Claude Code uses for calls routed through the
    /// installed plugin (the plugin registers its server under the
    /// key `"memory"`, giving the concrete prefix
    /// `mcp__plugin_mootx01_memory__`). A settings file with rules ONLY
    /// under `mcpPrefix` matches nothing for a plugin-routed call — every
    /// tier write in PermissionsWriter must cover BOTH prefixes.
    public static let pluginMcpPrefix = "mcp__plugin_mootx01_memory__"

    /// Prefix for the plugin server key `"mootx01"`. No grant path writes it.
    /// It is in the read set (`allReadPrefixes`) and the remove list (`remove`).
    public static let legacyPluginMcpPrefix = "mcp__plugin_mootx01_mootx01__"

    /// Every namespace prefix a tool name must be written under.
    public static let allPrefixes = [mcpPrefix, pluginMcpPrefix]

    /// Prefixes consulted when READING a tool's existing tier for
    /// cross-namespace inheritance: `allPrefixes` plus `legacyPluginMcpPrefix`.
    /// An explicit allow/ask/deny recorded under the legacy prefix is a decision
    /// about the capability, so `mergeTiered`'s inheritance must see it. Without
    /// it, the classifier default on the current prefixes would override the
    /// recorded decision. This is READ-only: `allPrefixes` remains the WRITE
    /// set, so a grant path never creates a legacy entry. `remove` strips one
    /// that already exists.
    public static let allReadPrefixes = allPrefixes + [legacyPluginMcpPrefix]

    /// Tool names retired from the installer authorization inventory. This is a
    /// defensive floor applied to whatever tool list is injected at the call site
    /// (both production call sites inject the in-process linked projection, which
    /// does not carry a retired name today). The filter guards against a future
    /// regression where a retired name re-enters the projection by mistake.
    public static let retiredToolNames: Set<String> = [
        "moot_file_packet",
        "moot_packet_get",
        "moot_packet_list",
        "moot_packet_lineage",
    ]

    static func authorizedToolNames(from toolNames: [String]) -> [String] {
        toolNames.filter { !retiredToolNames.contains($0) }
    }
}
