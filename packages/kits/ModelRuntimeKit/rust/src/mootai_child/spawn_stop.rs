use super::{spawn_named, State};

/// Only the stop spawn is injectable; reader, writer and idle watcher are real.
pub(super) fn spawn_stop(st: &State, run: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    #[cfg(test)]
    if st.fail_stop_spawn { return Err(std::io::Error::other("injected mootai-stop spawn failure")); }
    #[cfg(not(test))]
    let _ = st;
    spawn_named("mootai-stop", run)
}
