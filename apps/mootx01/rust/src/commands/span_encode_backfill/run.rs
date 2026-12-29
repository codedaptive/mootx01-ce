//! commands/span_encode_backfill/run.rs — the backfill: `run` is one function of 143 lines kept whole
//! under this conversion's no-logic-change rule, with the two constants only it reads.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::encoder::{
    EncoderModelSpec as EncoderSpec, Pooling as EncoderPooling, SpanEncoder,
};
use corpus_kit_providers::{model_dir_for, SpanEncoderFactory};
use genius_locus_kit::span_content_version::requires_repair;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::encoder_model_store::{EncoderModelStore, Pooling};
use persistence_kit::Storage;
use synapsekit::VectorStore;

use super::encode_drawer::encode_drawer;
use super::span_encode_report::SpanEncodeReport;
use super::BATCH_SIZE;

const REPAIR_PAGE_SIZE: usize = 200;
const SPAN_INDEXED_BIT: i64 = 1 << 27;

/// Encode every drawer whose bit 27 is clear under the active model.
///
/// `storage` is an opened estate whose LocusKit and SynapseKit schemas are
/// current (the upgrade step opened it through the registry's maintenance
/// path first); `store` is the drawer store over the same storage;
/// `data_dir` is the mootx01 data directory the model resolver searches
/// first (`<data_dir>/models/<id>`). `now_millis` (epoch milliseconds) stamps
/// the span rows' `filed_at` and is the instant of the bit-27 write's source
/// transaction (`set_span_indexed_at`); the backfill reads no clock. `unit` is
/// the estate's `encoder.bulk_compute_unit`: the backfill is a bulk lane.
///
/// The vector store is the storage's shared one, resolved as the first action
/// with `VectorStore::shared_for(storage, None)`. The backfill never builds a
/// store of its own, so its span rows land in the store every other caller of
/// this storage uses. A live store on this storage opened with a sidecar
/// refuses the lookup: the mismatch comes back as `Err` before the encoder
/// registry is seeded or a model directory is resolved.
pub(crate) fn run(
    storage: Arc<dyn Storage>,
    store: &dyn DrawerStore,
    data_dir: &Path,
    now_millis: i64,
    unit: corpus_kit::encoder::PlacementUnit,
) -> Result<SpanEncodeReport, super::upgrade::StepCause> {
    // First action, before the encoder registry seed and model resolution, so
    // a refused lookup fails the step before any model is loaded.
    let vectors = VectorStore::shared_for(Arc::clone(&storage), None)
        .map_err(super::upgrade::StepCause::owner_debug)?;
    let registry = EncoderModelStore::new(Arc::clone(&storage));
    // A CE 1.0.x estate arrives at format 19 with an empty registry: seed the
    // bundled model as the active row through the one construction site for the
    // seed row in the Rust port. The maintenance open seeds the registry through
    // activation once the manifest names the encoder; this call keeps the
    // backfill correct over its own storage (an estate whose embedding_provider
    // key was written after the open) and is idempotent otherwise. An estate
    // that already carries an active row keeps it; a later audition winner is
    // a row swap, not a reseed.
    EstateCoordinator::seed_default_encoder_model_in(&registry).map_err(super::upgrade::StepCause::owner_display)?;
    let Some(row) = registry.active().map_err(super::upgrade::StepCause::owner_display)? else {
        return Ok(SpanEncodeReport::NoActiveModel);
    };
    let Some(model_dir) = model_dir_for(&row.model_id, data_dir) else {
        return Ok(SpanEncodeReport::ModelUnavailable(format!(
            "no model directory for {}",
            row.model_id
        )));
    };
    let spec = EncoderSpec {
        model_id: row.model_id.clone(),
        model_version: row.model_version.clone(),
        dim: row.dim as usize,
        query_prefix: row.query_prefix.clone(),
        doc_prefix: row.doc_prefix.clone(),
        pooling: match row.pooling {
            Pooling::Mean => EncoderPooling::Mean,
            Pooling::Cls => EncoderPooling::Cls,
        },
        tokenizer_hash: row.tokenizer_hash.clone(),
        window_words: row.window_words as usize,
        overlap_divisor: row.overlap_divisor as usize,
        max_spans: row.max_spans as usize,
        max_sequence: row.max_sequence as usize,
    };
    let encoder: Box<dyn SpanEncoder> = match SpanEncoderFactory::make_with_batch(
        &spec, &model_dir, corpus_kit::encoder::DEFAULT_ENCODER_BATCH_SIZE,
        corpus_kit::encoder::configured_encode_threads(), unit,
    ) {
        Ok(e) => e,
        Err(e) => return Ok(SpanEncodeReport::ModelUnavailable(format!("{e:?}"))),
    };

    let mut drawers_done = 0usize;
    let mut spans_written = 0usize;

    // Repair rows written with the drawer SHA content_hash instead of the canonical FNV content version.
    // Their bit 27 is already set, so the ordinary debt scan below cannot see them. The bounded scan
    // leaves valid serving-generation span sets byte-for-byte untouched.
    let mut repair_cursor: Option<String> = None;
    loop {
        let page = store
            .active_drawers_after(repair_cursor.as_deref(), REPAIR_PAGE_SIZE)
            .map_err(super::upgrade::StepCause::owner_display)?;
        if page.is_empty() {
            break;
        }
        let indexed: Vec<_> = page
            .iter()
            .filter(|drawer| {
                !drawer.content.is_empty() && drawer.operational_bitmap & SPAN_INDEXED_BIT != 0
            })
            .collect();
        if !indexed.is_empty() {
            let ids: Vec<&str> = indexed.iter().map(|drawer| drawer.id.as_str()).collect();
            let snapshot = vectors
                .strict_span_vector_snapshot(&ids, &row.model_id)
                .map_err(super::upgrade::StepCause::owner_debug)?;
            for drawer in indexed {
                let rows = snapshot
                    .rows
                    .get(&drawer.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let malformed = snapshot
                    .malformed_rows
                    .iter()
                    .any(|bad| bad.item_id == drawer.id);
                if !requires_repair(&drawer.content, spec.dim, spec.max_spans, rows, malformed) {
                    continue;
                }
                spans_written += encode_drawer(
                    drawer,
                    &spec,
                    encoder.as_ref(),
                    &vectors,
                    &row.model_id,
                    &row.model_version,
                    now_millis,
                )?;
                drawers_done += 1;
            }
        }
        let short_page = page.len() < REPAIR_PAGE_SIZE;
        repair_cursor = page.last().map(|drawer| drawer.id.clone());
        if short_page {
            break;
        }
    }

    let mut cursor: Option<String> = None;
    loop {
        let batch = store
            .span_index_debt_batch(BATCH_SIZE, cursor.as_deref())
            .map_err(super::upgrade::StepCause::owner_display)?;
        if batch.is_empty() {
            break;
        }
        for drawer in &batch {
            spans_written += encode_drawer(
                drawer,
                &spec,
                encoder.as_ref(),
                &vectors,
                &row.model_id,
                &row.model_version,
                now_millis,
            )?;
            store
                .set_span_indexed_at(&drawer.id, now_millis)
                .map_err(super::upgrade::StepCause::owner_display)?;
            drawers_done += 1;
        }
        cursor = batch.last().map(|d| d.id.clone());
    }
    let remaining = store.count_span_index_debt().map_err(super::upgrade::StepCause::owner_display)?;
    Ok(SpanEncodeReport::Encoded {
        drawers: drawers_done,
        spans: spans_written,
        remaining,
    })
}
