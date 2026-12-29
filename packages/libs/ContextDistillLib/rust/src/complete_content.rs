//! Complete-form-visible-v6 composition. The caller supplies reference-expansion
//! limits and the token counter; every accepted transform is gated on its complete
//! rendered output. No product settings are read from disk.

mod json;
mod version;
mod repeat_legend;
mod visible_notice;
mod time_intro;
mod counter;
mod complete_content_result;
mod reference_expansion_error;
mod reference_expansion_limits;
mod reference_expansion_limits_impl;
mod expansion_result;
mod complete_content_reducer;
mod complete_content_reducer_impl;
mod lines;
mod decimal;
mod fences;
mod gated;
mod clocks;
mod ref_tags;
mod expand_refs;
mod repeat;
mod expand_visible;
mod visible_repeat;
mod timestamps;

pub use version::VERSION;
pub use repeat_legend::REPEAT_LEGEND;
pub use visible_notice::VISIBLE_NOTICE;
pub use complete_content_result::CompleteContentResult;
pub use reference_expansion_error::ReferenceExpansionError;
pub use reference_expansion_limits::ReferenceExpansionLimits;
pub use complete_content_reducer::CompleteContentReducer;
