// brain/span_encode_duty.rs — span-encode drain duty.
//
// Drain duty for the `span-encode` standing signal (signal 13, REM-ALPHA, 30 s).
// Encodes drawers with bit 27 clear into int8 span vectors and writes them
// to `vectors_v6` (contract §3).
//
// The duty reads drawers whose bit 27 is clear, windows their content with
// CorpusKit's `spanner`, encodes through the registered CorpusKit
// `SpanEncoder`, quantises with SubstrateKernel `int8_vec` (contract §4) and
// writes SynapseKit `SpanVectorInput` rows. `encode_batch_with` takes the
// estate and the store as trait objects so the tests run on fakes; the
// production seams (`estate_span_context.rs`, `vector_store_span_writer.rs`)
// are the real estate and store.
// The contract fixes the int8 rows, span ordering and bit-27 semantics.

mod batch_call;
mod default_batch_size;
mod encode_drawer;
mod encode_batch_with;
mod estate_coordinator_commit_span_encode;
mod estate_coordinator_prepare_span_encode_work;
mod estate_span_context;
mod run_span_encode_model;
mod span_encode_batch_result;
mod span_encode_context;
mod span_encode_failing;
mod span_encode_failure_kind;
mod span_encode_groups;
mod span_encode_ran;
mod span_encode_work;
mod span_write_chunk_probe;
mod span_inputs;
mod span_plan;
mod span_vector_writer;
mod stage_span_writes;
mod vector_store_span_writer;
mod write_chunk_drawers;
mod write_span_chunks;

pub use default_batch_size::DEFAULT_BATCH_SIZE;
pub use encode_batch_with::encode_batch_with;
pub use estate_span_context::EstateSpanContext;
pub use span_encode_batch_result::SpanEncodeBatchResult;
pub use span_encode_context::SpanEncodeContext;
pub(crate) use span_encode_failing::SpanEncodeFailing;
pub use span_encode_failure_kind::SpanEncodeFailureKind;
pub(crate) use run_span_encode_model::run_span_encode_model;
pub(crate) use span_encode_ran::SpanEncodeRan;
pub(crate) use span_encode_work::SpanEncodeWork;
pub use span_vector_writer::SpanVectorWriter;
pub use vector_store_span_writer::VectorStoreSpanWriter;
pub(crate) use write_chunk_drawers::WRITE_CHUNK_DRAWERS;

#[cfg(test)]
mod span_encode_test_support;

#[cfg(test)]
mod span_encode_duty_tests;

#[cfg(test)]
mod span_encode_groups_tests;

#[cfg(test)]
mod write_span_chunks_tests;
