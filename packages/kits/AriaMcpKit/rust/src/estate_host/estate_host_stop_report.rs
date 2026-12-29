/// What one `stop` did. Every call to `stop` on one host returns an equal
/// report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateHostStopReport {
    /// Worker loops joined. The governor thread and the matrix launch thread
    /// are not counted.
    pub workers_joined: usize,
    /// Worker threads still live when the close step ran. Zero after a clean
    /// join; a nonzero value means a worker outlived its join.
    pub live_workers_at_close: usize,
    /// Whether this stop closed the estate. False for a `Caller`-owned host
    /// (nothing attempted), and false when the estate was already not open.
    pub closed: bool,
    /// The close failure, when closing was attempted and failed. `None` when
    /// the close succeeded, was not attempted, or found the estate already
    /// not open.
    pub close_error: Option<String>,
}
