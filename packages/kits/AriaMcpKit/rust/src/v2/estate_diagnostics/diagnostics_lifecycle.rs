/// Only this lifecycle is eligible for public inventory counts and maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticsLifecycle {
    CurrentClusterA,
    Other,
}
