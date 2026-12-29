use corpus_kit::encoder::SpanEncoder;
use crate::brain::foreground_gate::ForegroundGate;

use super::span_plan::span_plan;
use super::stage_span_writes::{stage_span_writes, DrawerPlan};
use super::write_span_chunks::write_span_chunks;
use super::{SpanEncodeBatchResult, SpanEncodeContext, SpanVectorWriter};

pub fn encode_batch_with(
    context: &dyn SpanEncodeContext,
    encoder: Option<&dyn SpanEncoder>,
    writer: &dyn SpanVectorWriter,
    limit: usize,
    gate: Option<&ForegroundGate>,
) -> Result<SpanEncodeBatchResult, String> {
    let Some(encoder) = encoder else {
        return Ok(SpanEncodeBatchResult::default());
    };

    let pending = context.pending_span_encode_batch(limit)?;
    if pending.is_empty() {
        return Ok(SpanEncodeBatchResult::default());
    }

    let mut encoded_source_ids = Vec::new();
    let mut encoded = 0usize;
    let mut skipped = 0usize;
    let mut plans: Vec<DrawerPlan<'_>> = Vec::new();
    let mut all_texts: Vec<String> = Vec::new();
    for (drawer_id, content) in &pending {
        let plan = if content.is_empty() { None } else { span_plan(content, encoder.spec()) };
        let Some((bounds, texts)) = plan else {
            skipped += 1;
            continue;
        };
        let start = all_texts.len();
        all_texts.extend(texts);
        plans.push(DrawerPlan { drawer_id, content, bounds, range: start..all_texts.len() });
    }

    let staged = stage_span_writes(encoder, &plans, &all_texts, limit, gate);

    writer.begin_batch().map_err(|e| format!("span encode: begin batch: {e}"))?;
    let chunks = write_span_chunks(context, writer, staged.writes, gate);
    let mut failed = staged.failed + chunks.failed;
    for write in chunks.written {
        match context.set_span_indexed(&write.item_id, true) {
            Ok(()) => { encoded += 1; encoded_source_ids.push(write.item_id); }
            Err(error) => {
                eprintln!("mootx01 span encode: drawer={} error: {error}", write.item_id);
                failed += 1;
            }
        }
    }

    writer.end_batch().map_err(|e| format!("span encode: end batch: {e}"))?;

    Ok(SpanEncodeBatchResult {
        encoded,
        skipped: skipped + chunks.skipped,
        failed,
        encoded_source_ids,
        first_failure: staged.first_failure,
        gave_way: staged.gave_way || chunks.gave_way,
    })
}
