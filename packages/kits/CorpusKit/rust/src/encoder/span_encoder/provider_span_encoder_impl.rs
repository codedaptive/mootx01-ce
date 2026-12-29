// provider_span_encoder_impl.rs: `impl SpanEncoder for ProviderSpanEncoder`, with the threaded `encode_spans`.

use super::{EncoderError, ProviderSpanEncoder, SpanEncoder};
use crate::encoder::compute_placement::ComputePlacement;
use crate::encoder::spec::EncoderModelSpec;

impl SpanEncoder for ProviderSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        let prefixed = format!("{}{}", self.spec.query_prefix, text);
        let mut out = self.encode_batch(std::slice::from_ref(&prefixed))?;
        Ok(out.pop().expect("encode_batch returns one vector per text"))
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.inference.compute_placement()
    }

    fn dead_reason(&self) -> Option<String> {
        self.inference.dead_reason()
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let chunks: Vec<&[&str]> = spans.chunks(self.batch_size).collect();
        let workers = self.threads.min(chunks.len());
        if workers <= 1 {
            let mut out = Vec::with_capacity(spans.len());
            for chunk in chunks {
                out.extend(self.encode_chunk(chunk)?);
            }
            return Ok(out);
        }
        // Each worker takes the next unclaimed chunk index until none remain,
        // so a long chunk does not hold a short one behind it; the results are
        // slotted by chunk index and flattened in order. The first error wins
        // and the remaining chunks are abandoned, as the one-thread loop
        // would have stopped at that chunk.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let slots: Vec<std::sync::Mutex<Option<Result<Vec<Vec<f32>>, EncoderError>>>> =
            chunks.iter().map(|_| std::sync::Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(chunk) = chunks.get(index) else { break };
                    let result = self.encode_chunk(chunk);
                    let failed = result.is_err();
                    *slots[index].lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                    if failed {
                        // Stop this worker; the others stop when they see no
                        // chunk left or their own chunk fails.
                        next.store(chunks.len(), std::sync::atomic::Ordering::Relaxed);
                        break;
                    }
                });
            }
        });
        let mut out = Vec::with_capacity(spans.len());
        for slot in slots {
            match slot.into_inner().unwrap_or_else(|e| e.into_inner()) {
                Some(Ok(vectors)) => out.extend(vectors),
                Some(Err(error)) => return Err(error),
                // A chunk nobody reached because an earlier one failed: the
                // error for that earlier chunk is returned above, in order,
                // before this slot is read.
                None => {
                    return Err(EncoderError::InferenceFailed(format!(
                        "{}: a span chunk was abandoned after another chunk failed",
                        self.spec.model_id
                    )))
                }
            }
        }
        Ok(out)
    }
}
