//! config.rs — the bridge's JSON config schema and loader.
//!
//! The schema has two NAMED backends (`backendA`, `backendB`)
//! plus `primary` naming which starts as primary; each backend has a `verbMap`
//! naming its write/query tools, the argument keys, the constant write-context,
//! and the result format. The bridge is engine-agnostic — the verbMap is the
//! decoupling layer so the bridge is never hardcoded to MemPalace's or mootx01's
//! tool names.
//!
//! Zero external deps beyond serde/serde_json (the MOOTx01 standard). Defaults on
//! the optional fields match the mootx01 write case so a terse config still runs.

mod backend_config;
mod bridge_config;
mod bridge_config_impl;
mod config_error;
mod config_error_display;
mod config_error_error;
mod result_format;
mod verb_map;

pub use backend_config::BackendConfig;
pub use bridge_config::BridgeConfig;
pub use config_error::ConfigError;
pub use result_format::ResultFormat;
pub use verb_map::VerbMap;
