//! `moot_recall_composed` argument grammar: the ARIA door's snake_case
//! argument object decoded to CognitionKit's `ComposedRecallConfig`
//! (ARIA_MCP_SPEC.md § 4.3, COGNITIONKIT_SPEC.md § 4.9).
//!
//! No presets (ARIA_MCP_SPEC.md § 4.3): `gather`, `sequence.key` and
//! `select.pick` have no default and their absence is refused; every other
//! parameter takes the default named in [`defaults`]. Every refusal names the
//! argument path it refuses (`$.gather[0].chain.kinds`,
//! `$.select.thresholds[1].top_n.n`, ...).
//!
//! The shared vectors are
//! `Tests/Conformance/aria_v2_composed_recall_arguments.json`. Paths carry the
//! `$.` prefix here and are bare in the Swift port, each port's repo-wide
//! convention.

pub mod defaults;
mod decode_config;
mod keys;
mod kind_names;
mod search_limit_ceiling;
mod select;
mod sequence;
mod source;

// The leaf decoders and refusal builders shared by the gather, sequence and
// select slot decoders.
mod kind;
mod object;
mod optional_bool;
mod optional_positive;
mod optional_string;
mod positive;
mod refuse;
mod refuse_allowed;
mod required_number;
mod single_key;
mod strict_object;

pub use decode_config::decode_config;
pub use keys::KEYS;
pub use kind_names::KIND_NAMES;
pub use search_limit_ceiling::SEARCH_LIMIT_CEILING;
