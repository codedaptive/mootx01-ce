/// Moot Mode — the five-mode roster and each mode's variant names. Declaration
/// parsing is in `ModeDeclaration.swift`; the Recall variants are in `RecallVariant.swift`.
///
/// ## What a mode is
///
/// A mode is a named tool bundle (Recall / Filing / Lenses / Vault / Curator)
/// that tells an AI where to look first and lets a client that supports deferred
/// tool loading preload only the active bundle. Modes are ADVISORY and
/// fail-open: every tool keeps working in every mode. No tool is gated by the
/// active mode.
///
/// ## Mode declaration grammar
///
/// The MCP `mode` argument carries a declaration string:
///   `"Recall=Auto"` — mode name + variant (= signals that variants exist)
///   `"Recall"`       — bare name, advisory only
///
/// The `=` deliberately signals other variants to LLM readers.
///
/// ## Unknown mode / variant behavior
///
/// Unknown mode names and unknown variants are ACCEPTED but IGNORED, with a
/// hint line appended to the response. This is fail-open by spec design — in
/// deliberate contrast to the `answer` arg, which is fail-closed (unknown value
/// → invalidParams). Comments in ModeDeclaration.swift call this out explicitly
/// so future contributors do not accidentally invert the intent.
///
/// ## Recall variants
///
/// Recall is the only mode with declared variants that change behavior:
///   Recall=Auto    → answer:"auto" session default for moot_memory_search
///   Recall=Rows    → answer:"never" session default (rows-only, current default)
///   Recall=Answer  → answer:"always" session default
///
/// Per-call `answer` arg always overrides the sticky session default (most
/// specific wins). Bare `Recall` clears any sticky variant without setting a new one.

import Foundation

// MARK: - Mode roster

/// The five advisory mode names.
///
/// Each mode corresponds to a verb-family bundle (spec §2).
/// The raw value is the name as it appears in the `mode` argument and the echo tag.
public enum MootMode: String, CaseIterable, Sendable {
    case recall  = "Recall"
    case filing  = "Filing"
    case lenses  = "Lenses"
    case vault   = "Vault"
    case curator = "Curator"

    /// One-line contract for this mode, shown in `moot_estate_status` modes section.
    var contract: String {
        switch self {
        case .recall:  return "Find and read memories; hydrate only winners."
        case .filing:  return "Capture and organize; one fact per drawer."
        case .lenses:  return "Analyze the estate's shape; read-only."
        case .vault:   return "Import/export/reconcile; verify counts."
        case .curator: return "Review, confirm, retire; supersede not delete."
        }
    }

    /// Core tools for this mode (advisory; not enforced).
    var coreTools: [String] {
        switch self {
        case .recall:
            return ["moot_memory_search", "moot_memory_get", "moot_synthesize",
                    "moot_recall_temporal", "moot_recall_precise", "moot_recall_vague"]
        case .filing:
            return ["moot_file_memory", "moot_file_fact", "moot_link_memories",
                    "moot_move_memory", "moot_update_memory"]
        case .lenses:
            return ["moot_list_lenses"] // plus the moot_lens_* family
        case .vault:
            return ["moot_vault_export", "moot_vault_import",
                    "moot_palace_import", "moot_json_import"]
        case .curator:
            return ["moot_confirm_memory", "moot_retire_fact", "moot_review_fact",
                    "moot_hunt_contradictions", "moot_review_tunnel",
                    "moot_fact_timeline"]
        }
    }

    /// Core tools description for the teachme modes guide.
    ///
    /// For Lenses, appends "(plus the moot_lens_* family)" to make the full family
    /// visible in the guide text without listing every individual tool.
    /// Byte-identical with the Rust port on the `modesTeachmeGuide` surface.
    var coreToolsDescription: String {
        switch self {
        case .lenses: return "moot_list_lenses (plus the moot_lens_* family)"
        default:
            return coreTools.isEmpty ? "(applies broadly)" : coreTools.joined(separator: ", ")
        }
    }

    /// Infer the most likely mode for a given tool name (used for mode-attribution
    /// counters when no explicit mode arg is present).
    static func inferredBundle(for toolName: String) -> MootMode? {
        for mode in MootMode.allCases {
            if mode.coreTools.contains(toolName) { return mode }
        }
        // Fallback heuristics for tools not in any core list.
        if toolName.hasPrefix("moot_lens_") { return .lenses }
        if toolName.hasPrefix("moot_vault_") { return .vault }
        if toolName == "moot_memory_search" || toolName == "moot_memory_get" { return .recall }
        if toolName == "moot_file_memory" || toolName == "moot_update_memory" { return .filing }
        return nil
    }

    /// Variants defined for this mode, or empty when the mode has no behavior variants.
    var variantNames: [String] {
        switch self {
        case .recall:  return ["Auto", "Rows", "Answer"]
        default:       return []
        }
    }
}
