// Tests: the content_engine_queue::tests unit test
// the_drain_worker_backs_off_and_indexes_once_the_store_clears.

use super::*;
use queuekit::QueueClaimGate;

pub(super) fn content_drain_pass(
    engine: &CorpusContentEngine,
    queue: &ContentQueue,
    terminal_completions: &ContentTerminalCompletions,
    pending_publish: &mut bool,
    busy_backoff: &mut Option<Duration>,
    settle_owed_at: &mut Option<i64>,
    claim_gate: Option<&Arc<dyn QueueClaimGate>>,
) -> ContentPassEnd {
    match engine.drain_content_pass(queue, terminal_completions, claim_gate) {
        Ok(pass) if pass.deferred_busy > 0 => {
            if let Some(at) = pass.settle_skipped_at {
                *settle_owed_at = Some(at);
            }
            if pass.claimed > pass.deferred_busy {
                *pending_publish = true;
            }
            let pause = next_busy_backoff(*busy_backoff);
            *busy_backoff = Some(pause);
            eprintln!(
                "mootx01 content drain: store busy — {} job(s) left pending, retrying in {} ms",
                pass.deferred_busy,
                pause.as_millis()
            );
            ContentPassEnd::Pause(pause)
        }
        Ok(pass) if pass.claimed > 0 => {
            *busy_backoff = None;
            if let Some(at) = pass.settle_skipped_at {
                *settle_owed_at = Some(at);
            }
            *pending_publish = true;
            ContentPassEnd::Spin
        }
        Ok(_) => idle_pass(engine, claim_gate, pending_publish, busy_backoff, settle_owed_at),
        Err(e) if e.is_store_busy() => {
            let pause = next_busy_backoff(*busy_backoff);
            *busy_backoff = Some(pause);
            eprintln!(
                "mootx01 content drain: store busy — {e:?}; jobs left pending, retrying in {} ms",
                pause.as_millis()
            );
            ContentPassEnd::Pause(pause)
        }
        Err(e) => {
            *busy_backoff = None;
            eprintln!("mootx01 content drain loop error: {e:?}");
            ContentPassEnd::Idle
        }
    }
}

fn idle_pass(
    engine: &CorpusContentEngine,
    claim_gate: Option<&Arc<dyn QueueClaimGate>>,
    pending_publish: &mut bool,
    busy_backoff: &mut Option<Duration>,
    settle_owed_at: &mut Option<i64>,
) -> ContentPassEnd {
    if let Some(at) = *settle_owed_at {
        if let Some(end) = owed_settle_pass(engine, claim_gate, at, busy_backoff, settle_owed_at) {
            return end;
        }
    }
    *busy_backoff = None;
    if *pending_publish {
        match engine.publish_vector_index() {
            Ok(()) => *pending_publish = false,
            Err(e) => eprintln!("mootx01 content resident-index publish failed: {e:?}"),
        }
    }
    ContentPassEnd::Idle
}

fn owed_settle_pass(
    engine: &CorpusContentEngine,
    claim_gate: Option<&Arc<dyn QueueClaimGate>>,
    at: i64,
    busy_backoff: &mut Option<Duration>,
    settle_owed_at: &mut Option<i64>,
) -> Option<ContentPassEnd> {
    if crate::drain_claim_gate::refuses(claim_gate) {
        return Some(ContentPassEnd::Pause(crate::drain_claim_gate::CLAIM_GATE_RETRY_PAUSE));
    }
    match engine.settle_owed(at) {
        Ok(true) => {
            *settle_owed_at = None;
            None
        }
        Ok(false) => None,
        Err(e) if e.is_store_busy() => {
            engine.note_drain_busy_failure();
            let pause = next_busy_backoff(*busy_backoff);
            *busy_backoff = Some(pause);
            eprintln!(
                "mootx01 content drain: store busy — {e:?}; owed young-basis settle kept, retrying in {} ms",
                pause.as_millis()
            );
            Some(ContentPassEnd::Pause(pause))
        }
        Err(e) => {
            *settle_owed_at = None;
            *busy_backoff = None;
            eprintln!("mootx01 content drain: owed young-basis settle failed: {e:?}");
            Some(ContentPassEnd::Idle)
        }
    }
}
