// Pair scorer tests, one symbol per child module.
//! The cross-encoder contract: the packaged profile round-trips column-style,
//! the provider pair scorer keeps span order across batch boundaries and
//! refuses a seam that returns the wrong count or a non-finite logit, and
//! the rerank directive round-trips with the shared key names.
//!
//! Failure modes: a batch boundary that drops or reorders spans (the stage
//! would fuse a logit against the wrong candidate), a NaN that survives into
//! fusion, or a serialised key that drifts from the shared key names.

mod support;

mod cross_encoder_profile;
mod provider_pair_scorer;
mod dead_reason_contract;
mod rerank_directive;
