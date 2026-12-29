use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use super::{Inner, idle_eligible, now_millis, unload_due};

/// One manager-owned idle worker, never one thread per request. Lease and
/// activity changes wake it; the deadline is recomputed after every wake.
pub(super) fn idle_reaper(inner:Arc<Mutex<Inner>>,wake:Arc<Condvar>,shutdown:Arc<AtomicBool>,idle_millis:i64) {
    loop {
        if shutdown.load(Ordering::Acquire) { return; }
        let state=inner.lock().unwrap();
        let next=state.loaded.iter().filter(|(id,_)|idle_eligible(&state,id))
            .map(|(_,loaded)|loaded.last_use.saturating_add(idle_millis.max(0))).min();
        let wait=next.map(|deadline|deadline.saturating_sub(now_millis()).max(0) as u64)
            .unwrap_or(60_000).min(60_000);
        if wait>0 {
            let (state,_) =wake.wait_timeout(state,std::time::Duration::from_millis(wait)).unwrap();
            drop(state);
            continue;
        }
        drop(state);
        unload_due(&inner,&wake,now_millis(),idle_millis);
    }
}
