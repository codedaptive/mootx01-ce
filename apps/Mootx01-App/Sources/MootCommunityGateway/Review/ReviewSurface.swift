import Foundation

// MARK: - ReviewSurface

/// The ARIA tools a review may read. Raw values are the EXACT registered tool
/// names in the AriaMcpKit v2 catalog (`AriaV2SelectedCatalog`) — they are
/// passed straight to `ReviewSurfaceReading.call(_:arguments:)`, so a typo
/// here is a runtime tool-not-found, not a compile error.
///
/// Read verbs only. No mutation tool is reachable from this enum, which is what
/// makes the whole Review module structurally read-only (same discipline as the
/// review workers follow).
public enum ReviewSurface: String, Codable, Sendable, CaseIterable {
    /// Per-room momentum: recent attention share vs historical share.
    case themeWeather = "moot_lens_theme_weather"
    /// Recorded contradictions: `contradicts` tunnels + conflicting KG facts.
    case contradiction = "moot_lens_contradiction"
    /// Load-bearing memories by centrality over a wing's tunnel graph.
    case keystones = "moot_lens_keystones"
    /// Room-distribution divergence across a split instant.
    case drift = "moot_lens_drift"
    /// Lexical odd-ones-out within the recalled set.
    case cohesion = "moot_lens_cohesion"
    /// Hybrid BM25+vector drawer recall.
    case memorySearch = "moot_memory_search"
    /// Active KG facts.
    case factSearch = "moot_fact_search"
    /// Recent journal entries for an agent.
    case journal = "moot_read_journal"
}
