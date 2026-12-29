/// Where a host is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HostState {
    NotStarted,
    Running,
    Stopped,
}
