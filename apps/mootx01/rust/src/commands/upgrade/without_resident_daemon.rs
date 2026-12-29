use super::{hold_resident_serving, NoDaemon};

pub fn without_resident_daemon<T>(work: impl FnOnce() -> T) -> Option<T> {
    hold_resident_serving(false, None, &NoDaemon, work)
}
