//! `EncoderModelSpec` — the in-process form of one `encoder_models` row.
//!
//! Field names serialise to the row's column names (`serde(rename)`), so a JSON spec is a JSON row.

mod encoder_model_spec;
mod pooling;

pub use encoder_model_spec::EncoderModelSpec;
pub use pooling::Pooling;
