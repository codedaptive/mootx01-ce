use std::sync::Weak;
use std::time::Duration;
use super::{MootAIModelChild, Shared};

pub(super) fn watch_idle(shared: Weak<Shared>, serial: u64, idle: Duration) {
    let look = (idle / 4).clamp(Duration::from_millis(10), Duration::from_secs(1));
    loop {
        std::thread::sleep(look);
        let Some(shared) = shared.upgrade() else { return };
        let child = MootAIModelChild { shared };
        let mut st = child.lock();
        if st.child.as_ref().map(|running| running.serial) != Some(serial) {
            let fallback_pending = st.fallback_stop.is_some();
            child.release(st);
            if fallback_pending { continue; }
            return;
        }
        let idle_for = st.idle_since.filter(|_| st.in_flight.is_empty()).map(|since| since.elapsed());
        if idle_for.is_some_and(|idle_for| idle_for >= idle) {
            child.stop_child(&mut st);
            st.gpu_first.clear();
            st.start_unit = child.shared.requested_unit;
            let fallback_pending = st.fallback_stop.is_some();
            child.release(st);
            if fallback_pending { continue; }
            return;
        }
        child.release(st);
    }
}
