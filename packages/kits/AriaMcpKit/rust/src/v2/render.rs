//! Final typed v2 result projection.
//!
//! This module receives typed result data.  It never interprets runner
//! text or JSON, so a v2 response cannot inherit an accidental runner shape.

mod append_id_map_block;
mod append_structured_text;
mod apply_coaching_block;
mod apply_hint;
mod compact_text;
mod matching_excerpt;
mod refusal;
mod success;
mod v2_compact_text_scalar_limit;
mod v2_excerpt_lead_scalars;
mod v2_operational_refusal;
mod v2_operational_refusal_impl;
mod v2_result_meta;
mod v2_result_meta_impl;
mod v2_surface_version;
#[cfg(test)]
mod render_tests;
#[cfg(test)]
mod structured_text_tests;

pub use append_id_map_block::append_id_map_block;
pub use append_structured_text::append_structured_text;
pub use apply_coaching_block::apply_coaching_block;
pub use apply_hint::apply_hint;
pub use compact_text::compact_text;
pub use matching_excerpt::matching_excerpt;
pub use refusal::refusal;
pub use success::success;
pub use v2_compact_text_scalar_limit::V2_COMPACT_TEXT_SCALAR_LIMIT;
pub use v2_excerpt_lead_scalars::V2_EXCERPT_LEAD_SCALARS;
pub use v2_operational_refusal::V2OperationalRefusal;
pub use v2_result_meta::V2ResultMeta;
pub use v2_surface_version::V2_SURFACE_VERSION;
