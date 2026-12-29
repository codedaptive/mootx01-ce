//! The span-encoder registry (ENCODER_RERANK_CONTRACT §2, LocusKit schema
//! v19): one `encoder_models` row per shipped model per device, one row
//! active at a time (bit 0 of its `is_active` bitmap). The active row is
//! what the recall stage and the span-encode duty read; this store is the
//! only writer.
//!
//! Activation is the one operation with estate-wide reach: switching the
//! active model clears bit 27 (`SPAN_INDEXED`) on every drawer so the duty
//! re-encodes the whole estate under the new model. The rows of the old
//! model stay in `vectors` until `mootx01 upgrade`'s reclaim removes them;
//! they are never read because the recall stage queries by the ACTIVE
//! model id.
//!
//! Bit 27 is cleared row by row inside one transaction: persistence-kit's
//! RowStore has no bitwise UPDATE expression (an UPDATE takes literal
//! values), and the runtime path never issues backend SQL. Only rows that
//! carry the bit are touched, so a fresh estate pays one projected SELECT.

mod encoder_model_row;
mod encoder_model_store_activate;
mod encoder_model_store_read;
mod encoder_model_store_struct;
mod encoder_model_store_upsert;
mod pooling;
mod pooling_text;
mod t_encoder_models;

pub use self::encoder_model_row::EncoderModelRow;
pub use self::encoder_model_store_struct::EncoderModelStore;
pub use self::pooling::Pooling;
