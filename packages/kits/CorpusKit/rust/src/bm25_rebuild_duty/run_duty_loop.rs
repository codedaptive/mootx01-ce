use super::rebuild_back_off::BM25_REBUILD_BACK_OFF;
use super::rebuild_stream::{BM25_REBUILD_STREAM, send_if_needed};
use crate::drain_claim_gate::{CLAIM_GATE_RETRY_PAUSE, refused_claim, refused_pass};
use crate::engine::BM25RebuildOutcome;
use crate::{DrainClaimSite, InvertedIndexStore, sleep_unless_stopped};
use queuekit::{ObservationStatus, QueueBackend, QueueClaimGate, QueueError, QueueKit};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

pub(super) fn run_duty_loop<B: QueueBackend>(
    queue: Arc<QueueKit<B>>,
    gate: Option<Arc<dyn QueueClaimGate>>,
    store: Arc<InvertedIndexStore>,
    stopped: Arc<AtomicBool>,
) {
    while !stopped.load(Ordering::SeqCst) {
        if refused_pass(gate.as_ref(), None, &mut None, &stopped) || stopped.load(Ordering::SeqCst) {
            continue;
        }
        if refused_claim(DrainClaimSite::Bm25Rebuild, gate.as_ref(), None, &mut None, &stopped)
            || stopped.load(Ordering::SeqCst)
        {
            continue;
        }
        let pause = run_pass(&queue, gate.as_deref(), &store).unwrap_or_else(|error| {
            eprintln!("BM25 rebuild queue failed: {error:?}");
            CLAIM_GATE_RETRY_PAUSE
        });
        sleep_unless_stopped(&stopped, pause);
    }
}

fn run_pass<B: QueueBackend>(
    queue: &QueueKit<B>,
    gate: Option<&dyn QueueClaimGate>,
    store: &InvertedIndexStore,
) -> Result<Duration, QueueError> {
    use BM25RebuildOutcome::*;
    let Some((job, session)) = queue.drain_for_stream(&BM25_REBUILD_STREAM, 1, 0.0)?.pop() else {
        return Ok(CLAIM_GATE_RETRY_PAUSE);
    };
    let release = || queue.release(&job.id, &session);
    match store.run_rebuild_duty(&mut || gate.is_none_or(|gate| gate.may_claim())) {
        Ok(outcome @ (Swapped | NotNeeded | ReplayFailed)) => {
            if let Err(error) = queue.reply(&job.id, ObservationStatus::Done, Vec::new()) {
                release()?;
                return Err(error);
            }
            queue.purge_completed(&BM25_REBUILD_STREAM, i64::MAX, 1)?;
            if outcome == ReplayFailed || store.needs_rebuild() {
                send_if_needed(queue);
            }
            if outcome == ReplayFailed { return Ok(BM25_REBUILD_BACK_OFF); }
        }
        Ok(GaveWay) => {
            release()?;
            eprintln!("BM25 rebuild gave way");
        }
        Ok(Refused | Busy) => {
            release()?;
            return Ok(BM25_REBUILD_BACK_OFF);
        }
        Err(error) => {
            eprintln!("BM25 rebuild failed: {error:?}");
            release()?;
            return Ok(CLAIM_GATE_RETRY_PAUSE);
        }
    }
    Ok(Duration::ZERO)
}
