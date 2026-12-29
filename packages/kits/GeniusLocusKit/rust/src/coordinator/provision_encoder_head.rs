//! `EstateCoordinator::ENCODER_PROVIDER_ID`: `embedding_provider` value that activates the span
//! encoder.
//! `EstateCoordinator::ENCODER_HEAD_META_KEY`: Manifest key: BM25 head size the rerank stage
//! encodes (positive integer as text).
//! `EstateCoordinator::ENCODER_BATCH_META_KEY`: Manifest key: spans per inference batch in the duty
//! (positive integer as text).
//! `EstateCoordinator::DEFAULT_ENCODER_HEAD`: Default `encoder_head` when the manifest carries
//! none.
//! `EstateCoordinator::DEFAULT_ENCODER_BATCH`: Default `encoder_batch` when the manifest carries
//! none.
//! `EstateCoordinator::provision_encoder_head`: Store `encoder_head` on the estate manifest.

use super::*;

impl EstateCoordinator {
    // MARK: - Span encoder activation (embedding_provider = "encoder")

    /// `embedding_provider` value that activates the span encoder.
    pub const ENCODER_PROVIDER_ID: &str = "encoder";

    /// Manifest key: BM25 head size the rerank stage encodes (positive
    /// integer as text).
    pub const ENCODER_HEAD_META_KEY: &str = "encoder_head";

    /// Manifest key: spans per inference batch in the duty (positive integer
    /// as text).
    pub const ENCODER_BATCH_META_KEY: &str = "encoder_batch";

    /// Default `encoder_head` when the manifest carries none.
    pub const DEFAULT_ENCODER_HEAD: usize = 30;

    /// Default `encoder_batch` when the manifest carries none. The Rust port
    /// never runs on iOS, so this is the desktop value.
    pub const DEFAULT_ENCODER_BATCH: usize = 64;

    /// Store `encoder_head` on the estate manifest.
    pub fn provision_encoder_head(
        &self,
        handle: &EstateHandle,
        head: usize,
    ) -> Result<(), VerbDispatchError> {
        self.set_positive_int_meta(handle, Self::ENCODER_HEAD_META_KEY, head, "provisionEncoderHead")
    }
}
