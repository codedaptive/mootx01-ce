// fact_vectors/background_pass.rs — the background import-tail fact pass registry.

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;
use super::FactVectorPass;

impl EstateCoordinator {
    /// Begin a background import-tail fact pass for `handle` (AriaMcpKit's
    /// JSON import below the reindex cap). When none runs, registers one and
    /// opens a derived-rebuild span for it (`moot_rebuild_status` reports it,
    /// as it does the drawer backfill), and returns its serial: the caller
    /// spawns the pass, hands its thread to `attach_fact_vector_pass_thread`,
    /// and ends each walk with `fact_vector_pass_should_rerun`. When one
    /// already runs, marks it to walk the debt once more before finishing
    /// (so facts a later import filed are not missed behind its cursor) and
    /// returns `None`: the caller spawns nothing.
    pub fn begin_fact_vector_pass(&self, handle: &EstateHandle) -> Option<u64> {
        let mut passes = self.fact_vector_passes.borrow_mut();
        if let Some(running) = passes.get_mut(handle) {
            running.rerun = true;
            return None;
        }
        let serial = self.fact_vector_pass_serial.get().wrapping_add(1);
        self.fact_vector_pass_serial.set(serial);
        let span = self.open_derived_rebuild_span(handle);
        passes.insert(*handle, FactVectorPass { serial, span, thread: None, rerun: false });
        Some(serial)
    }

    /// Keep the spawned thread of pass `serial` so a caller can join it
    /// (`take_fact_vector_pass_thread`). A pass that already finished, or
    /// whose estate was closed, has no entry with this serial: the thread is
    /// dropped (detached), and it has ended or will end on its own.
    pub fn attach_fact_vector_pass_thread(
        &self,
        handle: &EstateHandle,
        serial: u64,
        thread: std::thread::JoinHandle<()>,
    ) {
        if let Some(pass) = self.fact_vector_passes.borrow_mut().get_mut(handle) {
            if pass.serial == serial {
                pass.thread = Some(thread);
            }
        }
    }

    /// Called by the background fact pass after each walk. When another
    /// import tail asked for a pass meanwhile, clears the mark and returns
    /// `true` (walk again). Otherwise ends the pass: drops its entry (its
    /// thread handle is dropped with it, detaching the running thread) and
    /// closes the span it opened, and returns `false`. A pass whose entry is
    /// gone or carries another serial (the estate was closed, and perhaps
    /// reopened) returns `false` and touches nothing: `close` already
    /// dropped its entry and span.
    pub fn fact_vector_pass_should_rerun(&self, handle: &EstateHandle, serial: u64) -> bool {
        let mut passes = self.fact_vector_passes.borrow_mut();
        let span = match passes.get_mut(handle) {
            Some(pass) if pass.serial == serial => {
                if pass.rerun {
                    pass.rerun = false;
                    return true;
                }
                pass.span
            }
            _ => return false,
        };
        passes.remove(handle);
        drop(passes);
        self.close_derived_rebuild_span(handle, span);
        false
    }

    /// Take the running background fact pass's thread for `handle`, to join
    /// it; `None` when no pass runs (none began, or it already finished).
    /// The pass stays registered, so a later import tail still marks it to
    /// rerun rather than starting a second one.
    pub fn take_fact_vector_pass_thread(&self, handle: &EstateHandle) -> Option<std::thread::JoinHandle<()>> {
        self.fact_vector_passes.borrow_mut().get_mut(handle).and_then(|pass| pass.thread.take())
    }

    /// Whether pass `serial` is still the registered pass for `handle`. The
    /// background thread asks before each page and ends its walk when it is
    /// not: `close` drops the entry, so a thread that outlives a close stops
    /// at its next page, and after a reopen of the same handle (whose own
    /// pass carries another serial) it never walks the reopened estate's
    /// debt beside that pass.
    pub fn fact_vector_pass_is_current(&self, handle: &EstateHandle, serial: u64) -> bool {
        self.fact_vector_passes.borrow().get(handle).is_some_and(|pass| pass.serial == serial)
    }
}
