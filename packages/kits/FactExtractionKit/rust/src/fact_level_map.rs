//! The finder package's `level-map.json`: per fact kind (a finder template) and quality level (a Jev
//! confidence level), the accept rule that replaces the kind's bins cut, and
//! the resolution of an estate's levels over it. Swift twin:
//! `FactLevelMap.swift`; shared vectors `Tests/Conformance/kgf_level_map_v1.json`
//! and `kgf_level_map_placeholder.json`.
mod fact_level_kind;
mod fact_level_map;
mod fact_level_resolution;
mod fact_level_rule;
mod fact_quality_default_level;
mod fact_quality_levels;
mod level_map_refusal;

pub use fact_level_kind::FactLevelKind;
pub use fact_level_map::FactLevelMap;
pub use fact_level_resolution::FactLevelResolution;
pub use fact_level_rule::FactLevelRule;
pub use fact_quality_default_level::FACT_QUALITY_DEFAULT_LEVEL;
pub use fact_quality_levels::FACT_QUALITY_LEVELS;
pub use level_map_refusal::level_map_refusal;
