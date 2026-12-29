//! The serving-generation stamp a `.vec` sidecar carries in its header.

use super::*;

/// The serving-generation registry a sidecar was built under: `model_id` to
/// `serving_generation`, one entry per `vector_generations` row. Empty when
/// no model has ever swapped generations.
pub type GenerationStamp = BTreeMap<String, i64>;
