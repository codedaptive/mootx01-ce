//! Shared selected-surface argument, result, and clock utilities.
//!
//! One item per file under `dispatch/`; this file declares them and re-exports
//! each at its `crate::dispatch::` path.

mod bench_clock_now;
mod bench_clock_parse_iso8601_ms;
mod clamp_limit;
mod decode_filter_chain;
mod error_result;
mod limit_hard_ceiling;
mod opt_float;
mod opt_integer;
mod optional_bool;
mod optional_float;
mod optional_integer;
mod optional_string;
mod recall_frame;
mod require_string;
mod text_result;
mod text_result_blocks;
mod wall_now;

pub use bench_clock_now::bench_clock_now;
pub(crate) use bench_clock_parse_iso8601_ms::bench_clock_parse_iso8601_ms;
pub use clamp_limit::clamp_limit;
pub use decode_filter_chain::decode_filter_chain;
pub use error_result::error_result;
pub use limit_hard_ceiling::LIMIT_HARD_CEILING;
pub use opt_float::opt_float;
pub use opt_integer::opt_integer;
pub use optional_bool::optional_bool;
pub use optional_float::optional_float;
pub use optional_integer::optional_integer;
pub use optional_string::optional_string;
pub use recall_frame::recall_frame;
pub use require_string::require_string;
pub use text_result::text_result;
pub use text_result_blocks::text_result_blocks;
pub use wall_now::wall_now;
