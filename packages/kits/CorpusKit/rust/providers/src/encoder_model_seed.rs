//! Hardcoded seed values for the bundled snowflake-arctic-embed-s encoder model.
//!
//! Two paths consume these constants to upsert an `encoder_models` row:
//!   - `EstateCoordinator::seed_default_encoder_model_in` (GeniusLocusKit):
//!     the GLK activation path, called at open (provision and serve) from
//!     `activate_span_encoder` with `seed_if_absent` true when the manifest
//!     names `embedding_provider = "encoder"` and no active row exists yet
//!     (seeding belongs to provision and serve). The
//!     span-encode duty's and the fact-vector pass's activation retries never
//!     seed.
//!   - `mootx01 upgrade`: the upgrade backfill, which seeds the row over a
//!     closed estate's storage so that pre-1.1 estates gain an active row on
//!     their next open.
//!
//! The row is inserted with `is_active = true` only when no active row exists;
//! an estate that already carries an active row (for example, a later audition
//! winner) keeps it unchanged.
//!
//! Both ports must carry identical values; the `seed_matches_checked_in_manifests`
//! test enforces agreement with the JSON manifests in `tools/encoder-models/`.
//!
//! To swap the winner (a different model ID from the audition):
//! 1. Update all constants below to match the new model's manifest.
//! 2. Re-run `tools/encoder-models/build-all.sh`.
//! 3. Replace the model directory in app resources and installer package.
//! Schema migration and re-encode are handled by `EncoderModelStore` and
//! the drain duty; this file is only the seed source.

/// Static seed values for the bundled snowflake-arctic-embed-s encoder model.
///
/// `mootx01 upgrade` and estate provisioning insert a row into
/// `encoder_models` from these constants when none exists.
pub struct EncoderModelSeed;

impl EncoderModelSeed {
    // ── Model identity ────────────────────────────────────────────────────────

    /// The model ID, format `<model>-w<window_words>` per contract §1.
    /// Changing the window size requires a new model ID and a full re-index.
    pub const MODEL_ID: &'static str = "arctic-embed-s-w60";

    /// Full pinned HF commit hash. A weights revision bump is a new
    /// `model_version` and triggers a re-index via the drain duty.
    pub const MODEL_VERSION: &'static str = "e596f507467533e48a2e17c007f0e1dacc837b33";

    /// Output dimension of snowflake-arctic-embed-s.
    pub const DIM: usize = 384;

    /// Arctic card query instruction; documents receive no prefix.
    pub const QUERY_PREFIX: &'static str = "Represent this sentence for searching relevant passages: ";

    /// No document prefix.
    pub const DOC_PREFIX: &'static str = "";

    /// Pooling strategy stored in the registry row.
    pub const POOLING: &'static str = "cls";

    /// sha256(vocab.txt) at pinned HF revision e596f507467533e48a2e17c007f0e1dacc837b33.
    /// Verified by `ModelDirectoryResolver` at load time; stored in
    /// `encoder_models.tokenizer_hash`. Identical across Apple and Linux/Windows
    /// manifests because both platforms ship the same vocab file.
    pub const TOKENIZER_HASH: &'static str =
        "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3";

    // ── Span parameters ───────────────────────────────────────────────────────

    /// Sliding-window width in words. Encoded in the model ID ("w60").
    pub const WINDOW_WORDS: usize = 60;

    /// step = WINDOW_WORDS / OVERLAP_DIVISOR = 30 words of stride.
    pub const OVERLAP_DIVISOR: usize = 2;

    /// Hard ceiling on spans per drawer: at most 32 span vectors of `DIM` floats.
    pub const MAX_SPANS: usize = 32;

    /// Model max-sequence in tokens (snowflake-arctic-embed-s max_position_embeddings).
    pub const MAX_SEQUENCE: usize = 512;
}

#[cfg(test)]
mod tests;
