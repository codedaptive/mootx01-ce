use std::sync::Arc;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::span_content_version::span_content_version;
use locus_kit::frames::CaptureFrame;
use persistence_kit::storage::Storage;
use synapsekit::SpanVectorInput;

use super::support::{NOW, provision_glk_estate, frame};

// MARK: - Span-encoded estate helpers (fact, container and Arctic reads)

/// The span model every test below writes its rows under. Two-dimensional int8
/// rows keep each vector readable as a point on a plane.
pub(super) const SPAN_MODEL: &str = "recall-tombstone-filter-w60";
pub(super) const SPAN_MODEL_VERSION: &str = "1.0";
/// The wing every span-test drawer is captured into.
const SPAN_WING: &str = "recall-tombstone";
/// The dequantisation scale of every row: `[100, 0]` reads as the unit x-axis.
const SCALE: f32 = 0.01;

/// A span encoder that embeds every text as the unit x-axis. Registering it
/// makes `SPAN_MODEL` the estate's span model, which the fact reads, the
/// container fold and the Arctic read all take their model from. No text is
/// encoded: each test writes its span rows directly, so the rows are exact.
struct FixedEncoder {
    spec: EncoderModelSpec,
}

impl FixedEncoder {
    fn new() -> Self {
        Self {
            spec: EncoderModelSpec {
                model_id: SPAN_MODEL.into(),
                model_version: SPAN_MODEL_VERSION.into(),
                dim: 2,
                query_prefix: String::new(),
                doc_prefix: String::new(),
                pooling: Pooling::Mean,
                tokenizer_hash: "recall-tombstone-filter".into(),
                window_words: 60,
                overlap_divisor: 2,
                max_spans: 8,
                max_sequence: 512,
            },
        }
    }
}

impl SpanEncoder for FixedEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }

    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![1.0, 0.0])
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0]).collect())
    }
}

/// A provisioned estate with `FixedEncoder` registered as its span encoder.
pub(super) fn encoded_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let (mut coord, handle, storage) = provision_glk_estate();
    coord.register_span_encoder(&handle, Arc::new(FixedEncoder::new()));
    (coord, handle, storage)
}

/// The span rows for one item: one per entry of `vectors`, indexed by position,
/// each stamped with `content_version`. The drawer reads admit a row only when
/// its version matches the drawer's current content. A fact's rows carry its
/// source drawer id in that slot instead (`fact_vectors.rs`, `ext.cv`).
pub(super) fn span_rows_at(content_version: String, vectors: &[[i8; 2]]) -> Vec<SpanVectorInput> {
    vectors
        .iter()
        .enumerate()
        .map(|(index, int8)| SpanVectorInput {
            index: index as u32,
            int8: int8.to_vec(),
            scale: SCALE,
            start_word: 0,
            end_word: 1,
            content_version: content_version.clone(),
        })
        .collect()
}

/// A capture frame for the span tests. Each one sets a wing as well as a room,
/// so the container folds run at both levels and a room of one wing is a
/// container of its own.
fn span_frame(content: &str, room: &str) -> CaptureFrame {
    let mut frame = frame(content, room);
    frame.wing = Some(SPAN_WING.into());
    frame
}

/// Capture `content` into `room`, mark it span-indexed (bit 27, which the fact
/// reads require), and write its span rows. Returns the drawer id.
pub(super) fn capture_span_indexed(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    content: &str,
    room: &str,
    rows: &[[i8; 2]],
) -> String {
    let drawer = coord.capture(handle, span_frame(content, room), NOW).expect("capture");
    coord
        .estate_for(handle)
        .expect("estate")
        .set_span_indexed_at(&drawer.id, NOW)
        .expect("set_span_indexed_at");
    coord
        .vector_store_for(handle)
        .expect("vector store")
        .write_span_vectors(
            &drawer.id,
            SPAN_MODEL,
            SPAN_MODEL_VERSION,
            &span_rows_at(span_content_version(content), rows),
            NOW,
        )
        .expect("span rows");
    drawer.id
}
