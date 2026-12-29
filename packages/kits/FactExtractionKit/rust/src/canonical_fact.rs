//! Deterministic canonical values for the shared fact-shape catalog.

mod canonical_fact_input;
mod canonical_fact_modality;
mod canonical_fact_normalizer;
mod canonical_fact_polarity;
mod canonical_fact_rejection;
mod canonical_fact_value;
mod canonical_fact_value_type;
mod canonical_temporal_precision;
mod date_parts;
mod date_value;
mod explicit_date_precision;
mod normalize_date;
mod normalize_text;

pub use canonical_fact_input::CanonicalFactInput;
pub use canonical_fact_modality::CanonicalFactModality;
pub use canonical_fact_normalizer::CanonicalFactNormalizer;
pub use canonical_fact_polarity::CanonicalFactPolarity;
pub use canonical_fact_rejection::CanonicalFactRejection;
pub use canonical_fact_value::CanonicalFactValue;
pub use canonical_fact_value_type::CanonicalFactValueType;
pub use canonical_temporal_precision::CanonicalTemporalPrecision;
pub(crate) use explicit_date_precision::explicit_date_precision;
pub use normalize_text::normalize_text;

#[cfg(test)]
mod multilingual_calendar_tests;
