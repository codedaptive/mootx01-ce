use crate::RuntimeFailure;

/// Why a request through the child failed: a `RuntimeFailure` (one the child
/// named on the wire, `UnavailableBackend` while the breaker is open,
/// `UnsupportedPackage` for a package not loaded through this child,
/// `Cancelled`), the child's own error answer (`Answered`, with its wire code
/// for each kit's client to map), or a failure of the child itself:
/// `MalformedResponse` for a protocol fault or an answer missing its payload,
/// `Unavailable` when the child cannot start, and `PreviousChildNotExited` when
/// a start finds the child the parent ended still resident past its reap
/// deadline. Swift twin: `MootAIFailure`.
#[derive(Debug, PartialEq)]
pub enum MootAIFailure {
    /// A failure the child named on the wire, or the parent's own.
    Runtime(RuntimeFailure),
    /// A child the parent ended (a graceful stop, a restart, a death, a watchdog,
    /// a protocol fault, a launch that failed after its spawn) has no confirmed
    /// exit when its reap deadline expired. The deadline is counted from the end
    /// of the kill phase's first look: after the SIGKILL when that look read the
    /// child running, or, when no signal was permitted, from the end of a look
    /// whose poll failed or (a fallback stop) from its first kill-phase attempt
    /// on a busy handle. `waited_seconds` is the deadline's length, not the time
    /// since the stop began. `process_id` is that child's pid. The child counts
    /// as still resident, so a start fails with this at once, launches nothing
    /// and does not wait; the first start after the reap ends launches one child
    /// (S-196). The text is the same in both ports: `waited_seconds` prints to
    /// one decimal place. Its "after its kill" names the start of that kill-phase
    /// budget, whether or not a SIGKILL was sent; it does not say the child was
    /// signalled, nor that its pid is safe to signal or reap.
    PreviousChildNotExited { process_id: u32, waited_seconds: f64 },
    /// The child cannot start ("mootai executable is unavailable", "start mootai: ...").
    Unavailable(String),
    /// "mootai child died twice on one request: <reason>".
    InferenceFailed(String),
    /// "mootai answered out of protocol: <reason>", and an answer missing its payload.
    MalformedResponse(String),
    /// "mootai request deadline exceeded".
    TimedOut(String),
    /// The child's own error answer: its wire code (`waiting`, `modelOff`,
    /// `unavailable`, ...) and text.
    Answered { code: Option<String>, message: String },
}
