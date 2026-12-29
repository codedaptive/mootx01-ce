use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;
use locus_kit::estate::Estate;
use synapsekit::VectorStore;

use super::{encode_batch_with, EstateSpanContext, SpanEncodeRan, VectorStoreSpanWriter};
use crate::brain::foreground_gate::ForegroundGate;
use crate::fact_vectors::{encode_fact_halves, FactVectorBatchPrep};

pub(crate) fn run_span_encode_model(
    estate: &Estate,
    encoder: Option<&dyn SpanEncoder>,
    store: &Arc<VectorStore>,
    limit: usize,
    mut facts: FactVectorBatchPrep,
    gate: Option<&ForegroundGate>,
    now_millis: i64,
) -> Result<SpanEncodeRan, String> {
    let context = EstateSpanContext { estate, now_millis };
    let writer = VectorStoreSpanWriter { store: Arc::clone(store), filed_at: now_millis };
    let drawers = encode_batch_with(&context, encoder, &writer, limit, gate)?;
    let fact_halves = encoder.map(|encoder| {
        let (halves, gave_way) = encode_fact_halves(&facts.pending, encoder, gate);
        facts.gave_way |= gave_way;
        (halves, encoder.spec().clone())
    });
    Ok(SpanEncodeRan { drawers, facts, fact_halves, store: Arc::clone(store) })
}
