/// What one nonblocking look at a stopping child found.
pub(super) enum Polled {
    /// The child has exited and is reaped: its exit status was read, or the OS
    /// answered ECHILD, which for a child this process spawned means another
    /// process reaped it (the status is lost, the child is gone). Either way
    /// the stop is complete and nothing is signalled.
    Exited,
    /// The child is still running (in tests, held by the reap hold).
    Running,
    /// The poll failed with an error other than ECHILD. Whether the child
    /// exited is unknown, and the pid may no longer be this process's child (the
    /// kernel reuses pids), so a SIGKILL on this evidence could reach an
    /// unrelated process: nothing is signalled, the stop stays pending, and a
    /// later poll decides.
    Failed(std::io::Error),
}
