// matrix/refresh/matrix_refresh_worker/request.rs — starts a refresh pass on its
// own thread, or joins the active one.
use std::sync::{atomic::Ordering, Arc, Condvar, Mutex};

use super::super::{MatrixRefreshDisposition, MatrixRefreshLimits, MatrixRefreshTicket, Run};
use super::MatrixRefreshWorker;
use crate::matrix::record_store::{check_cancel, corrupt};
use crate::matrix::MatrixRecordError;

impl MatrixRefreshWorker {
    pub fn request(
        self: &Arc<Self>,
        now_millis: i64,
        limits: MatrixRefreshLimits,
        training_only: bool,
    ) -> Result<(MatrixRefreshDisposition, MatrixRefreshTicket), MatrixRecordError> {
        let mut state = self.state.lock().unwrap();
        check_cancel(&self.cancel)?;
        if let Some(run) = &state.active {
            if run.training && !training_only {
                return Err(MatrixRecordError::PublicationConflict);
            }
            #[cfg(feature = "test-seams")]
            self.test_seams.note_coalesced();
            return Ok((
                MatrixRefreshDisposition::Coalesced,
                MatrixRefreshTicket { run: run.clone() },
            ));
        }
        let run = Arc::new(Run {
            result: Mutex::new(None),
            done: Condvar::new(),
            training: training_only,
        });
        state.active = Some(run.clone());
        state.status.phase = "running".into();
        state.status.reason = None;
        let owner = self.clone();
        let work = run.clone();
        let spawned = std::thread::Builder::new()
            .name("matrix-refresh".into())
            .spawn(move || {
                // Always notify waiters, even if the computation panics on corrupt input.
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    owner.compute(now_millis, limits, training_only)
                }))
                .unwrap_or_else(|_| Err(corrupt("refresh panicked")));
                let mut state = owner.state.lock().unwrap();
                match &result {
                    Ok(Some(tier)) if !owner.cancel.load(Ordering::Acquire) => {
                        *owner.serving.write().unwrap() = Some(tier.clone());
                        state.status.watermark = tier.last_hlc;
                        state.status.phase = "idle".into();
                    }
                    Ok(_) => {
                        state.status.phase = "idle".into();
                        state.status.reason =
                            Some("training gate dormant; no refresh performed".into());
                    }
                    Err(error) => {
                        state.status.phase = match error {
                            MatrixRecordError::WorkingSetLimit(_)
                            | MatrixRecordError::SourceChanged
                            | MatrixRecordError::PublicationConflict => "deferred",
                            _ => "failed",
                        }
                        .into();
                        state.status.reason = Some(error.to_string());
                    }
                }
                state.active = None;
                *work.result.lock().unwrap() = Some(result);
                work.done.notify_all();
            });
        if let Err(e) = spawned {
            let error = MatrixRecordError::ThreadUnavailable(e.to_string());
            state.active = None;
            state.status.phase = "failed".into();
            state.status.reason = Some(error.to_string());
            return Err(error);
        }
        Ok((
            MatrixRefreshDisposition::Queued,
            MatrixRefreshTicket { run },
        ))
    }
}
