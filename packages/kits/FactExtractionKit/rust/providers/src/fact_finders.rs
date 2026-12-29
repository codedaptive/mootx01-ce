//! The finder router's package and selector (contract C4 v3, C16 v3): a
//! `kgf-finders-v2` package and the selector that routes each record through
//! it. Swift twin: `FactFinderPackage.swift`; shared vector
//! `Tests/Conformance/kgf_finders_v2.json`.

mod fact_finder;
mod fact_finder_member_ref;
mod fact_finder_package;
mod fact_finder_package_files;
mod fact_finder_package_load;
mod fact_finder_package_quality_levels;
mod fact_finder_seed;
mod fact_finder_selector;
mod fact_finder_variant;
mod fact_finders_architecture;
mod gliclass_member_boundaries;
mod finder_classify;
mod finder_loop_file;
mod finder_names;
mod level_map_file;
mod raw_manifest;
mod support;

pub use fact_finder::FactFinder;
pub use fact_finder_member_ref::FactFinderMemberRef;
pub use fact_finder_package::FactFinderPackage;
pub use fact_finder_seed::FactFinderSeed;
pub use fact_finder_selector::FactFinderSelector;
pub use fact_finder_variant::FactFinderVariant;
pub use fact_finders_architecture::FACT_FINDERS_ARCHITECTURE;
pub use finder_classify::FinderClassify;
pub use finder_loop_file::FINDER_LOOP_FILE;
pub use finder_names::FINDER_NAMES;
pub use level_map_file::LEVEL_MAP_FILE;
