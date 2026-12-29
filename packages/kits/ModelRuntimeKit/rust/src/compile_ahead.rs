mod model_unit_compile;
mod scope;
mod compile_units;
mod compile;
mod compile_model;
mod queue;
mod load_at_use;
mod waiting_on_compile_ahead;
mod host_error_for_captured;
mod compile_by_model;
#[cfg(test)]
mod load_at_use_tests;
#[cfg(test)]
mod compile_units_tests;
#[cfg(test)]
mod host_error_for_captured_tests;
#[cfg(test)]
mod compile_by_model_tests;

pub use model_unit_compile::*;
pub use scope::{capturing_missing, is_capturing_missing, note_missing, pinned_unit, Captured};
pub(crate) use scope::{announce, capturing, note_no_rung, note_waiting, pin_barred, record_outcome};
#[cfg(test)]
pub(crate) use scope::pinned;
pub use compile::*;
pub use compile_model::*;
pub use queue::*;
pub use load_at_use::load_at_use;
pub(crate) use waiting_on_compile_ahead::waiting_on_compile_ahead;
pub use host_error_for_captured::host_error_for_captured;
pub use compile_by_model::compile_by_model;

pub const COMPILING_AHEAD_REASON: &str = "compiled entry missing; compiling ahead";
pub const NOT_COMPILED_AT_USE_REASON: &str = "compiled entry missing; not compiled at use";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub model: String,
    pub reason: String,
}
