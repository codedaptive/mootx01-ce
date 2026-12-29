import Foundation

/// The per-kind quality levels a user picks: a Jev
/// confidence level, strictest first. A fact kind is a finder template. Rust:
/// `FACT_QUALITY_LEVELS`, `FACT_QUALITY_DEFAULT_LEVEL`.
public enum FactQualityLevel {
    /// The levels, strictest first; a fallback walks this list towards the
    /// loosest from the level asked for.
    public static let levels = [95, 90, 85, 80, 75]
    /// Every kind's level until the estate sets one.
    public static let defaultLevel = 90
}
