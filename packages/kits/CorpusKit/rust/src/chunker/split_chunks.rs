// split_chunks.rs: `split_chunks`, the pure segmentation, and its one helper `flush`.

use super::ChunkerConfiguration;
use crate::chunk::Chunk;
use eidetic_lib::segmenter;
use std::collections::BTreeMap;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
use substrate_types::hlc::HLC;

/// Pure segmentation; the writer assigns the HLC before persisting these chunks.
pub(crate) fn split_chunks(text: &str, source_id: &str, config: ChunkerConfiguration) -> Vec<Chunk> {
    let segments: Vec<String> = if config.respect_sentences {
        segmenter::sentences(text)
    } else {
        vec![text.to_string()]
    };

    let mut chunks: Vec<Chunk> = Vec::new();
    let mut buffer = String::new();
    let mut buffer_start: usize = 0;
    let mut current_offset: usize = 0;

    for segment in segments {
        let seg_len = segment.chars().count();
        if buffer.is_empty() {
            buffer_start = current_offset;
        }
        let buf_len = buffer.chars().count();
        if buf_len + seg_len <= config.target_chars || buffer.is_empty() {
            buffer.push_str(&segment);
        } else {
            flush(
                &mut chunks,
                &mut buffer,
                &mut buffer_start,
                source_id,
                config,
            );
            if buffer.is_empty() {
                buffer_start = current_offset;
            }
            buffer.push_str(&segment);
        }
        current_offset += seg_len;
        if buffer.chars().count() >= config.target_chars {
            flush(
                &mut chunks,
                &mut buffer,
                &mut buffer_start,
                source_id,
                config,
            );
        }
    }

    if !buffer.is_empty() {
        let hlc = HLC::new(0, 0, 1);
        chunks.push(Chunk::content_addressed(
            source_id,
            buffer_start,
            buffer.chars().count(),
            buffer.clone(),
            hlc,
            BTreeMap::new(),
        ));
    }
    chunks
}

fn flush(
    chunks: &mut Vec<Chunk>,
    buffer: &mut String,
    buffer_start: &mut usize,
    source_id: &str,
    config: ChunkerConfiguration,
) {
    if buffer.is_empty() {
        return;
    }
    let buf_len = buffer.chars().count();
    let hlc = HLC::new(0, 0, 1);
    chunks.push(Chunk::content_addressed(
        source_id,
        *buffer_start,
        buf_len,
        buffer.clone(),
        hlc,
        BTreeMap::new(),
    ));
    // Begin next buffer at (current end) minus overlap.
    let overlap = config.overlap_chars.min(buf_len);
    let next_start = *buffer_start + buf_len - overlap;
    if overlap > 0 {
        let drop_count = buf_len - overlap;
        let new_buffer: String = buffer.chars().skip(drop_count).collect();
        *buffer = new_buffer;
    } else {
        buffer.clear();
    }
    *buffer_start = next_start;
}
