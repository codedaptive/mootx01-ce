/// The levels a user picks, strictest first; a fallback walks this list
/// towards the loosest from the level asked for. Swift: `FactQualityLevel.levels`.
pub const FACT_QUALITY_LEVELS: [u8; 5] = [95, 90, 85, 80, 75];
