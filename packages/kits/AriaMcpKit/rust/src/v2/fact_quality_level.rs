//! The per-fact-kind quality level as MCP tools.
//!
//! Shaped like the recall settings tools (`recall_settings`): a status and a
//! set tool over the served estate's `fact_extraction.level.<kind>` rows
//! (GeniusLocusKit `estate_preference_table::quality_level_rows` /
//! `set_quality_level`). A level is a Jev confidence level (95, 90, 85, 80 or
//! 75); a kind with no row is at 90. The finder package's level map turns a
//! kind's level into its accept rule (FactExtractionKit `FactLevelMap`).
//!
//! - `moot_fact_quality_level_status` takes no argument and reports every fact
//!   kind with its level and origin (`setting`, `default`, or `refused` for a
//!   stored value that names no level, which keeps fact extraction off until
//!   it is set again). A pure read (effect `read`, the frozen read set).
//! - `moot_fact_quality_level_set` takes `kind` and `level` (both required,
//!   both strings from their enums), writes the row and reads that kind back;
//!   the reply is `V2SettingSetConfirmation::fact_quality_level`'s (the origin,
//!   and the level only when another one is in force). A mutation
//!   (`tool_mutation_inventory`): a frozen serve refuses it.
//!
//! A level takes effect when the server next builds its fact extractor (its
//! next start, or fact extraction turned off and on), as the other fact chain
//! rows do.

mod change_takes_effect;
mod execute_set;
mod execute_status;
mod fact_quality_level_tools;
mod level_json;
mod levels;
mod table;
mod text;
mod v2_fact_quality_level_set_request;
mod v2_fact_quality_level_set_request_decode;
mod v2_fact_quality_level_status_request;
mod v2_fact_quality_level_status_request_decode;
mod v2_kind_level;
#[cfg(test)]
mod levels_tests;

pub(crate) use change_takes_effect::CHANGE_TAKES_EFFECT;
pub use execute_set::execute_set;
pub use execute_status::execute_status;
pub use fact_quality_level_tools::{FACT_QUALITY_LEVEL_SET_TOOL, FACT_QUALITY_LEVEL_STATUS_TOOL};
pub use levels::levels;
pub use text::text;
pub use v2_fact_quality_level_set_request::V2FactQualityLevelSetRequest;
pub use v2_fact_quality_level_status_request::V2FactQualityLevelStatusRequest;
pub use v2_kind_level::V2KindLevel;
