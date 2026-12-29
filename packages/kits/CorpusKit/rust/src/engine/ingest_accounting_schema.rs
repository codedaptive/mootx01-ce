//! Shared, local ingest-accounting metadata. Registration and transactions belong to the caller;
//! these readers never initialize authority or mutate a checkpoint.

mod append_bytes;
mod bitmap;
mod bootstrap_needed;
mod canonical_chunk_id;
mod check_identity;
mod checked_successor;
mod corpus_accounting_checkpoint;
mod corpus_accounting_resource_token;
mod corpus_accounting_snapshot;
mod corpus_accounting_version_binding;
mod decode_bindings;
mod decode_checkpoint;
mod decode_snapshot;
mod encode_bindings;
mod encode_snapshot;
mod frame_reader;
mod malformed;
mod nonnegative;
mod positive;
mod read_checkpoint;
mod read_snapshot;
mod required_blob;
mod required_int;
mod required_text;
mod required_timestamp;
mod schema_declaration;
mod validate_model_work_row;
mod validate_snapshot;
mod validate_work_row;

use append_bytes::append_bytes;
use bitmap::bitmap;
pub(crate) use bootstrap_needed::bootstrap_needed;
use canonical_chunk_id::canonical_chunk_id;
use check_identity::check_identity;
pub(crate) use checked_successor::checked_successor;
pub(crate) use corpus_accounting_checkpoint::CorpusAccountingCheckpoint;
pub(crate) use corpus_accounting_resource_token::CorpusAccountingResourceToken;
pub(crate) use corpus_accounting_snapshot::CorpusAccountingSnapshot;
pub(crate) use corpus_accounting_version_binding::CorpusAccountingVersionBinding;
pub(crate) use decode_bindings::decode_bindings;
use decode_checkpoint::decode_checkpoint;
pub(crate) use decode_snapshot::decode_snapshot;
pub(crate) use encode_bindings::encode_bindings;
pub(crate) use encode_snapshot::encode_snapshot;
use frame_reader::FrameReader;
use malformed::malformed;
use nonnegative::nonnegative;
use positive::positive;
pub(crate) use read_checkpoint::read_checkpoint;
pub(crate) use read_snapshot::read_snapshot;
use required_blob::required_blob;
use required_int::required_int;
use required_text::required_text;
use required_timestamp::required_timestamp;
pub(crate) use schema_declaration::schema_declaration;
pub(crate) use validate_model_work_row::validate_model_work_row;
pub(crate) use validate_snapshot::validate_snapshot;
pub(crate) use validate_work_row::validate_work_row;

const KIT_ID: &str = "CorpusKitIngestWork";
const WORK: &str = "corpus_ingest_work";
const MODEL_WORK: &str = "corpus_ingest_model_work";
const CHECKPOINTS: &str = "corpus_ingest_checkpoints";

// Assigned v1 bits; all other bits are reserved and rejected.
// Work requirements: 0 keyword, 1 per-model. Lifecycle: 0 held-live, 1 retired-erased.
// Model requirements: 0 counts payment, 1 resident installation.
// Representation and derived: 0 binary/index-0, 1 dense/index-1.
// Payment: 0 counts applied, 1 resident installed.
const V1_BITS: i64 = 0b11;
const COUNTS_BIT: i64 = 1;
