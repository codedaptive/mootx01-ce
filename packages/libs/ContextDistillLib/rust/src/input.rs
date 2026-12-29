//! Per-record input contract for the distillation algorithms.
//!
//! Only the source text (`original`) and the enrichment trailer
//! (`enrichment_trailer`) are inputs. Other JSONL fields are expected
//! outputs, drawer metadata, or harness-only configuration.

mod distillation_input;
mod distillation_input_impl;

pub use distillation_input::DistillationInput;
