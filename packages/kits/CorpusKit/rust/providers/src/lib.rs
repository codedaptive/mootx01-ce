// The crate index: `mod` lines and `pub use` re-exports with their doc comments; it stays over 150 lines because its lines keep the public paths and the test-only modules' declarations.
//! corpus-kit-providers: concrete `Tokenizer` implementations and concrete
//! `synapsekit::EmbeddingProvider` implementations (the named text
//! providers) over a host-supplied inference seam.
//!
//! The crate ships:
//! - `DeterministicTokenizer`: the no-host fallback tokenizer. It folds
//!   token strings through `substrate_types::fnv`, so its ids are
//!   bit-identical across ports.
//! - `MiniLMTextProvider`: the MiniLM text provider (always compiled).
//! - `RandomIndexingProvider`: the always-on distributional provider;
//!   feeds dreaming, contradiction, and consolidation.
//! - `LsaProvider`: the LSA distributional provider (always compiled).
//!
//! The WordPiece tokenizer lives in `onnx_tokenizer` behind the `onnx`
//! feature. The real tokenizers come with the host's model bundle (see
//! `text_providers` for the parity reasoning).
//!
//! Core `corpus-kit` is provider-free; only the `Tokenizer` trait lives
//! there. The `EmbeddingProvider` trait lives in `synapsekit`, and the
//! concrete text providers in this crate conform to it directly.
//!
//! ## Default ensemble
//!
//! `default_ensemble()` returns the RandomIndexingProvider only. The LSA
//! provider compiles unconditionally but is not in the default set.

pub mod deterministic_tokenizer;
// Shared little-endian binary codec for distributional-provider basis
// serialization, used by RandomIndexing and LSA. The byte layout is the
// cross-port contract.
pub mod basis_codec;
// Shared term-document count builder used by LSA and RI. Owns vocab
// encounter-order construction, TF counts, DF counts, and the one smoothed
// IDF function.
pub mod term_document_counts;
// The ONE pooling function for the term-vector distributional provider
// (RI): IDF-weighted sum of the distinct terms' vectors, L2-normalised,
// corpus-mean direction removed, L2-normalised. Documents and queries share it.
pub mod distributional_pooling;
pub mod random_indexing;
// MiniLM text provider — always compiled; used by the encoder rerank lane.
pub mod text_providers;
// Default recall ensemble: returns the RandomIndexingProvider only.
pub mod default_ensemble;

// IDF-reduced vocabulary selection for dense factorization providers (LSA).
pub mod reduced_vocab;
// Semantic fusion signal: LSA/SVD distributional-semantics provider.
// Uses substrate_ml::svd::JacobiSvd, which is deterministic.
pub mod lsa;

// The fixed shapes an encoder asset carries and the plan that cuts a batch
// onto them. Pure; always compiled so the pick rule is tested without a runtime.
pub mod shape_ladder;
// ONNX Runtime seams (RUST_ONNX_ENCODER_SPEC): the tokenizer over vocab.txt,
// the per-shape session set with its placement, and the span and pair
// inference seams. Compiled only with the `onnx` feature.
#[cfg(feature = "onnx")]
pub mod onnx_tokenizer;
#[cfg(feature = "onnx")]
pub mod onnx_graph_set;
#[cfg(feature = "onnx")]
pub mod onnx_call_bounds;
#[cfg(feature = "onnx")]
pub(crate) mod onnx_call_gate;
#[cfg(feature = "onnx")]
pub(crate) mod call_op;
#[cfg(feature = "onnx")]
pub(crate) mod dead_or_overrun;
#[cfg(feature = "onnx")]
pub(crate) mod onnx_session_maker;
#[cfg(feature = "onnx")]
pub(crate) mod engine_reattempt_due;
#[cfg(feature = "onnx")]
pub(crate) mod reattempt_clock;
#[cfg(feature = "onnx")]
pub(crate) mod fall_back_watch;
#[cfg(feature = "onnx")]
pub(crate) mod fall_back_woken;
#[cfg(feature = "onnx")]
pub(crate) mod fall_back_moving;
#[cfg(feature = "onnx")]
pub(crate) mod wait_for_move;
/// The bounded-call gate, its classifiers, the fall-back watch and the
/// re-attempt clock, for the integration program's thread-starting tests
/// (tests/integration). It exists only with the `test-seams` feature and is
/// absent from the shipped build.
#[cfg(all(feature = "onnx", feature = "test-seams"))]
pub mod deadline_test_seams {
    pub use crate::call_op::CallOp;
    pub use crate::dead_or_overrun::{is_dead_or_overrun, passes_through};
    pub use crate::fall_back_moving::Moving;
    pub use crate::fall_back_watch::FallBackWatch;
    pub use crate::fall_back_woken::Woken;
    pub use crate::onnx_call_gate::OnnxCallGate;
    pub use crate::reattempt_clock::now;
    pub use crate::wait_for_move::wait_for_move;
}
/// The Neural Engine rule for the ONNX encoders' Core ML provider.
pub mod engine_refusal;
#[cfg(all(feature = "onnx", feature = "test-seams"))]
mod warm_engine_entry_for_test;
#[cfg(all(feature = "onnx", feature = "test-seams"))]
pub use warm_engine_entry_for_test::warm_engine_entry_for_test;
// CorpusKit's models under ModelRuntimeKit's `ModelHost`.
pub mod hosting;
pub(crate) mod model_compute_unit_of;
pub(crate) mod placement_unit_of;
pub mod mootai_encode_channel;
mod mootai_child_encode_channel;
pub mod child_span_encoder;
mod span_encoder_for_child_span_encoder;
pub mod child_pair_scorer;
mod pair_scorer_for_child_pair_scorer;
pub(crate) mod child_model_exchange;
pub(crate) mod child_encoder_error_map;
pub(crate) mod child_encoder_placement;
#[cfg(feature = "onnx")]
pub mod onnx_span_inference;
#[cfg(feature = "onnx")]
pub mod onnx_minilm_provider;
#[cfg(feature = "onnx")]
pub mod onnx_pair_inference;
#[cfg(feature = "onnx")]
pub mod onnx_pair_form;
#[cfg(feature = "onnx")]
pub mod onnx_input_form;
#[cfg(feature = "onnx")]
pub mod pad_chunk_planes;
pub mod span_encoder_factory;
pub mod pair_scorer_factory;
// Callback-only accounting bridge for loaded native model adapters.
pub mod runtime_accounting;
pub mod model_directory_resolver;
// Hardcoded seed constants for the bundled arctic-embed-s encoder model.
// Consumed by the GLK activation path (`EstateCoordinator::seed_default_encoder_model_in`,
// called at open when the manifest names `embedding_provider = "encoder"`) and
// by `mootx01 upgrade` to INSERT the initial `encoder_models` row.
pub mod encoder_model_seed;

pub use basis_codec::{BasisCodecError, BasisReader, BasisWriter, BASIS_FORMAT_VERSION};
pub use deterministic_tokenizer::DeterministicTokenizer;
pub use term_document_counts::{smoothed_inverse_document_frequency, TermDocumentCounts};
pub use distributional_pooling::{mean_direction, pool, remove_mean_direction};
pub use random_indexing::{
    RandomIndexingProvider, RI_DIMENSION, RI_NONZEROS, RI_PROJECTION_SEED, RI_WINDOW,
    ri_index_vector,
};
pub use text_providers::MiniLMTextProvider;
pub use lsa::{LsaProvider, LSA_DEFAULT_RANK, LSA_PROJECTION_SEED};
pub use default_ensemble::default_ensemble;
pub use span_encoder_factory::{SpanEncoderFactory, VOCABULARY_FILE_NAME};
pub use shape_ladder::{Chunk, InferenceShape, ShapeLadder};
#[cfg(feature = "onnx")]
pub use onnx_span_inference::OnnxSpanInference;
#[cfg(feature = "onnx")]
pub use onnx_minilm_provider::OnnxMiniLMProvider;
#[cfg(feature = "onnx")]
pub use onnx_pair_inference::OnnxPairInference;
#[cfg(feature = "onnx")]
pub use onnx_call_bounds::OnnxCallBounds;
pub use pair_scorer_factory::PairScorerFactory;
pub use mootai_encode_channel::MootAIEncodeChannel;
pub use child_span_encoder::ChildSpanEncoder;
pub use child_pair_scorer::ChildPairScorer;
pub use runtime_accounting::{ExternalModelResourceEstimate, RuntimeModelAccountingContext};
pub mod wing_lexicon_store;
pub use model_directory_resolver::model_dir_for;
pub use encoder_model_seed::EncoderModelSeed;

pub mod scoped_lsa;
mod scoped_lsa_max_cells;
pub use scoped_lsa::{ScopedLsaIndex, ScopedLsaDocument, ScopedBuildRequest, ScopedBuildReport, ScopedLsaRead};
#[cfg(feature = "test-seams")]
pub use scoped_lsa_max_cells::with_scoped_lsa_max_cells_on_this_thread;

pub mod room_topic_store;
pub use room_topic_store::{RoomTopicStore, RoomTopicDocument, RoomTopicBuildOptions, RoomTopicBuildReport, RoomTopicRead};


/// The integration tests' scratch-directory guard, shared with the unit tests.
#[cfg(test)]
#[path = "../tests/scratch/mod.rs"]
pub(crate) mod test_scratch;

/// Every schema declaration this crate ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration::ladder_ends_at_declared_version`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. A new declaration joins this list.
#[cfg(test)]
mod ladder_end_tests;
#[cfg(test)]
mod dead_reason_stand_in;
