use synapsekit::vector_store::SpanVectorWrite;

use crate::brain::foreground_gate::ForegroundGate;
use crate::span_content_version::span_content_version;

use super::span_write_chunk_probe::span_write_gives_way;
use super::write_chunk_drawers::WRITE_CHUNK_DRAWERS;
use super::{SpanEncodeContext, SpanVectorWriter};

#[derive(Default)]
pub(super) struct WrittenSpanChunks {
    pub(super) written: Vec<SpanVectorWrite>,
    pub(super) skipped: usize,
    pub(super) failed: usize,
    pub(super) gave_way: bool,
}

impl WrittenSpanChunks {
    fn live_writes(&mut self, context: &dyn SpanEncodeContext, chunk: Vec<(SpanVectorWrite, &str)>) -> Vec<SpanVectorWrite> {
        let mut live = Vec::new();
        for (write, content) in chunk {
            match context.live_span_encode_content(&write.item_id) {
                Ok(Some(live_content)) if span_content_version(&live_content) == span_content_version(content) => live.push(write),
                Ok(_) => self.skipped += 1,
                Err(error) => {
                    eprintln!("mootx01 span encode: drawer={} error: {error}", write.item_id);
                    self.failed += 1;
                }
            }
        }
        live
    }

    fn write_chunk(&mut self, writer: &dyn SpanVectorWriter, live: Vec<SpanVectorWrite>) {
        let Err(error) = writer.write_span_vectors_batch(&live) else {
            self.written.extend(live);
            return;
        };
        eprintln!("mootx01 span encode: batch span write failed ({error}); writing per drawer");
        for write in live {
            match writer.write_span_vectors_batch(std::slice::from_ref(&write)) {
                Ok(()) => self.written.push(write),
                Err(error) => {
                    eprintln!("mootx01 span encode: drawer={} error: {error}", write.item_id);
                    self.failed += 1;
                }
            }
        }
    }
}

pub(super) fn write_span_chunks(
    context: &dyn SpanEncodeContext,
    writer: &dyn SpanVectorWriter,
    writes: Vec<(SpanVectorWrite, &str)>,
    gate: Option<&ForegroundGate>,
) -> WrittenSpanChunks {
    let mut outcome = WrittenSpanChunks::default();
    let mut rest = writes.into_iter();
    while !rest.as_slice().is_empty() {
        if span_write_gives_way(gate) {
            eprintln!("mootx01 span encode: {} owed, gave way", rest.len());
            outcome.gave_way = true;
            break;
        }
        let live = outcome.live_writes(context, rest.by_ref().take(WRITE_CHUNK_DRAWERS).collect());
        if !live.is_empty() {
            outcome.write_chunk(writer, live);
        }
    }
    outcome
}
