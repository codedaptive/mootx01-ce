//! Encoder contract: the registry-row value type, the span windowing rule,
//! the `SpanEncoder` trait and the concrete provider-backed encoder; and the
//! cross-encoder contract: the packaged profile, the `PairScorer` trait, the
//! concrete provider-backed scorer and the request-borne `RerankDirective`.
//!
//! The factories that turn a model directory into a `SpanEncoder` or a `PairScorer` live in
//! `corpus-kit-providers` (`SpanEncoderFactory`, `PairScorerFactory`)
//! because they instantiate the inference runtimes; this module holds only
//! what the recall stages and the duty need to name: the contracts, where a
//! loaded model runs (`ComputePlacement`) and which runtime the factories
//! build on (`EncoderRuntime`).

pub mod compute_placement;
pub mod cross_encoder_profile;
pub mod encoder_runtime;
pub mod pair_scorer;
pub mod rerank_directive;
pub mod span_encoder;
pub mod spanner;
pub mod spec;

pub use compute_placement::{ComputePlacement, PlacementUnit};
pub use cross_encoder_profile::{CrossEncoderEffort, CrossEncoderProfile};
pub use encoder_runtime::{configured_encoder_runtime, EncoderRuntime, ENCODER_RUNTIME_ENVIRONMENT_KEY};
pub use pair_scorer::{PairInference, PairScorer, ProviderPairScorer, DEFAULT_PAIR_BATCH_SIZE};
pub use rerank_directive::{RerankAction, RerankDirective};
pub use span_encoder::{
    configured_encode_threads, EmbeddingProviderSpanInference, EncoderError, ProviderSpanEncoder,
    SpanEncoder, SpanInference, DEFAULT_ENCODER_BATCH_SIZE, ENCODE_THREADS_ENVIRONMENT_KEY,
};
pub use spec::{EncoderModelSpec, Pooling};
