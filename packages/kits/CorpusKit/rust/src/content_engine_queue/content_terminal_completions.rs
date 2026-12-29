// content_terminal_completions.rs: the accounting of engine queue writes
// (enqueues, claims and terminal replies) that the drain waiter reads, so a
// committed queue depth is trusted only across no active write.
//
// Tests: the content_engine_queue::tests unit tests
// await_drain_waits_for_terminal_commit, terminal_commits_rearm_drain_window
// and terminal_completion_error_propagates_and_leaves_reference_recoverable.

use super::*;

#[derive(Default)]
struct ContentTerminalCompletionState {
    active: usize,
    generation: u64,
    last_outstanding: Option<usize>,
}

/// Engine queue writes (enqueues, claims and terminal replies) remain active through
/// backend commit or rollback. Every exit changes the generation, invalidating counts
/// read across any of them.
#[derive(Default)]
pub(super) struct ContentTerminalCompletions {
    state: Mutex<ContentTerminalCompletionState>,
    write_turn: Mutex<()>,
}

impl ContentTerminalCompletions {
    fn lock(&self) -> Result<MutexGuard<'_, ContentTerminalCompletionState>, QueueError> {
        self.state.lock().map_err(|_| {
            QueueError::BackendUnavailable("content completion lock poisoned".into())
        })
    }

    pub(super) fn begin(&self, queue: &ContentQueue) -> Result<ContentTerminalCompletion<'_>, QueueError> {
        // Serialize enqueue/claim/reply brackets, not preparation or callbacks.
        // Sampling before the next bracket preserves a committed low even if no
        // waiter observes the brief idle interval between successive replies.
        let turn = self
            .write_turn
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut state = self.lock()?;
        state.last_outstanding =
            Some(queue.outstanding_count_for_stream(&content_encode_stream_id())?);
        state.active += 1;
        Ok(ContentTerminalCompletion { completions: self, _turn: turn })
    }

    /// Return committed emptiness and the latest trusted depth. An active bracket
    /// cannot satisfy emptiness, but cannot hide a low committed before it began.
    pub(super) fn observe(&self, queue: &ContentQueue) -> Result<(bool, Option<usize>), QueueError> {
        let generation = self.lock()?.generation;
        let outstanding = queue.outstanding_count_for_stream(&content_encode_stream_id())?;
        let mut state = self.lock()?;
        let settled = state.active == 0 && state.generation == generation;
        if settled {
            state.last_outstanding = Some(outstanding);
        }
        Ok((settled && outstanding == 0, state.last_outstanding))
    }

    pub(super) fn await_committed(&self, queue: &ContentQueue, window: Duration) -> Result<(), QueueError> {
        let mut deadline = Instant::now() + window;
        let mut lowest_outstanding = self.observe(queue)?.1.unwrap_or(usize::MAX);
        loop {
            // One zero-window backend poll per iteration keeps overrides that drive real work,
            // without letting an inner deadline outlive this committed-depth window.
            // No accounting lock spans the call or the work it may drive.
            let ready = match queue.await_drain_for_stream(
                &content_encode_stream_id(),
                Duration::from_millis(50),
                Duration::ZERO,
            ) {
                Ok(()) => true,
                Err(QueueError::DrainTimeout { .. }) => false,
                Err(error) => return Err(error),
            };
            let (empty, outstanding) = self.observe(queue)?;
            if ready && empty {
                return Ok(());
            }
            if let Some(outstanding) = outstanding {
                if outstanding < lowest_outstanding && lowest_outstanding != usize::MAX {
                    // A committed new low wins over a timeout whose reply
                    // predates that commit, even with a zero-length window.
                    lowest_outstanding = outstanding;
                    deadline = Instant::now() + window;
                    continue;
                }
                lowest_outstanding = lowest_outstanding.min(outstanding);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                // Diagnostic depths remain the backend's actual reads, even if
                // its connection sees zero inside an active terminal transaction.
                return Err(QueueError::DrainTimeout {
                    pending: queue.pending_count_for_stream(&content_encode_stream_id())?,
                    in_flight: queue.in_flight_count_for_stream(&content_encode_stream_id())?,
                });
            }
            std::thread::sleep(Duration::from_millis(50).min(remaining));
        }
    }

    pub(super) fn reply_committed(
        &self,
        queue: &ContentQueue,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<(), QueueError> {
        // PersistenceKit's batch default commits each job separately. Fence at
        // that boundary so later replies do not hide an earlier committed low.
        for completion in completions {
            let _completion = self.begin(queue)?;
            queue.reply_batch(std::slice::from_ref(completion))?;
        }
        Ok(())
    }
}

pub(super) struct ContentTerminalCompletion<'a> {
    completions: &'a ContentTerminalCompletions,
    _turn: MutexGuard<'a, ()>,
}

impl Drop for ContentTerminalCompletion<'_> {
    fn drop(&mut self) {
        // Cleanup also runs during unwinding; it must not panic on a poisoned lock.
        let mut state = self
            .completions
            .state
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        state.active -= 1;
        state.generation = state.generation.wrapping_add(1);
    }
}
