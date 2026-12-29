//! The finder router (contract C16 v3) and the
//! score byte it decides on. Integer math only, so both ports decide bit for
//! bit. Shared vectors: `Tests/Conformance/signal_quant_v1.json`,
//! `kgf_router_config_v2.json` and `kgf_router_parity_v2.json`. Swift twin:
//! `FactFinderRouter.swift`.
mod fact_judge_switch;
mod fact_receipt_bypass;
mod fact_routed_template;
mod fact_router_config;
mod fact_router_config_parse;
mod fact_router_curves;
mod fact_router_group;
mod fact_router_output;
mod fact_router_threshold_mode;
mod fact_setting_source;
mod is_router_id;
mod json_has_duplicate_keys;
mod json_integer;
mod json_is_well_formed;
mod json_maximum_nesting;
mod json_number_digits;
mod json_number_exponent;
mod json_number_exponent_characters;
mod json_number_length;
mod number_within_bounds;
mod record_bytes;
mod record_bytes_type;
mod route_bin;
mod route_record;
mod router_refusal;
mod signal_boundaries;
mod signal_byte;

pub use fact_judge_switch::FactJudgeSwitch;
pub use fact_receipt_bypass::FactReceiptBypass;
pub use fact_routed_template::FactRoutedTemplate;
pub use fact_router_config::FactRouterConfig;
pub use fact_router_curves::FactRouterCurves;
pub use fact_router_group::FactRouterGroup;
pub use fact_router_output::FactRouterOutput;
pub use fact_router_threshold_mode::FactRouterThresholdMode;
pub use fact_setting_source::FactSettingSource;
pub use is_router_id::is_router_id;
pub use json_has_duplicate_keys::json_has_duplicate_keys;
pub(crate) use json_integer::json_integer;
pub use json_is_well_formed::json_is_well_formed;
pub use json_maximum_nesting::JSON_MAXIMUM_NESTING;
pub use json_number_digits::JSON_NUMBER_DIGITS;
pub use json_number_exponent::JSON_NUMBER_EXPONENT;
pub use json_number_exponent_characters::JSON_NUMBER_EXPONENT_CHARACTERS;
pub use json_number_length::JSON_NUMBER_LENGTH;
pub use record_bytes::record_bytes;
pub use record_bytes_type::RecordBytes;
pub use route_bin::route_bin;
pub use route_record::route_record;
pub use signal_boundaries::signal_boundaries;
pub use signal_byte::signal_byte;
