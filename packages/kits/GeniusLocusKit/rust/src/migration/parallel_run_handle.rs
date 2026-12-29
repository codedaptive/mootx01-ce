// parallel_run_handle.rs: the dual-estate parallel capture run handle.

use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;
use crate::intake::WriteMode;
use locus_kit::drawer::Drawer;
use locus_kit::frames::CaptureFrame;

use super::{MigrationError, ParallelCaptureMode};

/// Controls a dual-estate parallel capture run.
///
/// `stopped` is an `AtomicBool`, a thread-safe one-way latch that needs no lock.
///
/// The `stopped: AtomicBool` is NOT a schema-entity bitmap violation.
/// `ParallelRunHandle` is a transient control object that is never
/// persisted to SQLite. The no-Bool-on-entities rule applies
/// exclusively to persisted nouns.
pub struct ParallelRunHandle {
    /// The source estate (the estate being migrated away from).
    pub source: EstateHandle,
    /// The target estate (the estate being migrated into).
    pub target: EstateHandle,
    /// How new captures are routed during this run.
    pub mode: ParallelCaptureMode,
    /// Whether this run has been stopped. Once true, all subsequent
    /// `capture` calls return `MigrationError::ParallelRunStopped`.
    stopped: AtomicBool,
}

impl ParallelRunHandle {
    /// Construct a parallel run handle. Only `run_parallel` should
    /// create handles; callers receive them back and never construct
    /// their own.
    pub(crate) fn new(
        source: EstateHandle,
        target: EstateHandle,
        mode: ParallelCaptureMode,
    ) -> Self {
        ParallelRunHandle {
            source,
            target,
            mode,
            stopped: AtomicBool::new(false),
        }
    }

    /// File a new drawer according to the run's capture mode.
    ///
    /// Routes the capture to the target, both estates, or target-only
    /// (with source readable) depending on `mode`. Returns
    /// `Err(MigrationError::ParallelRunStopped)` if `stop()` has been
    /// called.
    ///
    /// Takes `coord: &mut EstateCoordinator` so it can route through
    /// `capture_with_mode(WriteMode::Regular)` — the mode-aware path that
    /// runs FDC classification and enqueues the corpus ingest job. A row-only
    /// write would leave migrated rows with no FDC anchor and no encode queue entry.
    pub fn capture(
        &self,
        coord: &mut EstateCoordinator,
        frame: CaptureFrame,
        now_ms: i64,
    ) -> Result<Drawer, MigrationError> {
        if self.stopped.load(AtomicOrdering::Acquire) {
            return Err(MigrationError::ParallelRunStopped);
        }
        // Mode-aware path: migrated rows get FDC classification and corpus ingest queue entries.
        let do_capture = |c: &mut EstateCoordinator, h: &EstateHandle, f: CaptureFrame| {
            c.capture_with_mode(h, f, now_ms, WriteMode::Regular)
                .map_err(|_| MigrationError::TargetEstateNotOpen)
        };
        match self.mode {
            ParallelCaptureMode::WriteToTarget | ParallelCaptureMode::ReadFromSource => {
                do_capture(coord, &self.target, frame)
            }
            ParallelCaptureMode::MirrorBoth => {
                // Both must succeed. Target result is returned.
                let target_result = do_capture(coord, &self.target, frame.clone())?;
                let _ = do_capture(coord, &self.source, frame)?;
                Ok(target_result)
            }
        }
    }

    /// Permanently stop this parallel run. Once stopped, all
    /// subsequent `capture` calls return
    /// `MigrationError::ParallelRunStopped`. Irreversible.
    pub fn stop(&self) {
        self.stopped.store(true, AtomicOrdering::Release);
    }

    /// Whether this handle has been stopped.
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(AtomicOrdering::Acquire)
    }
}
