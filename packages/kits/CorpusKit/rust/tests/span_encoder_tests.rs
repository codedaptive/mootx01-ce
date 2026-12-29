// Span encoder tests, one symbol per child module.
//! `ProviderSpanEncoder` over a fake provider: prefixes applied, vectors
//! L2-normalised, order kept across batch boundaries, empty span → zero
//! vector, wrong seam dimension → `InferenceFailed`.
//!
//! Failure modes: a prefix that is not applied (the provider would see the
//! bare text), a vector returned without normalisation, a batch boundary
//! that drops or reorders spans.

mod support;

mod provider_span_encoder;
mod dead_reason_contract;
mod with_threads;
mod configured_encode_threads;
mod encoder_model_spec;
