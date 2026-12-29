import Foundation

/// The window mode for temporal recall (decision record
/// DECISION_SEARCH_STRATEGY_RECIPES_2026-08-19, item 4, ruling Q1).
public enum TemporalWindowMode: String, Sendable {
    /// The window is a BOOST: in-window candidates rank first, everything
    /// else is retained after them. Safe against a wrong date parse.
    case loose
    /// The window is a HARD FILTER: only in-window candidates return. The
    /// retry/refocus mode for when a loose or ordinary recall came back weak.
    case tight
}
