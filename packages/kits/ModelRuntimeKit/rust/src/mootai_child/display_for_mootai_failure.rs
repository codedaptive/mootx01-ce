use std::fmt;
use super::MootAIFailure;

/// A failure of the child itself, and the child's own error answer, print
/// their message alone, as Swift's `MootAIFailure.description` does; a start
/// refused past the reap deadline prints the pid and the seconds waited, the
/// same text in both ports; a `RuntimeFailure` prints as `mootai: <wire name>`
/// (its `runtime_failure_name`), e.g. `mootai: resourceDenied`.
impl fmt::Display for MootAIFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Runtime(failure) => write!(f, "mootai: {failure}"),
            Self::PreviousChildNotExited { process_id, waited_seconds } =>
                write!(f, "mootai: the previous child {process_id} has not exited {waited_seconds:.1} s after its kill"),
            Self::Unavailable(message) | Self::InferenceFailed(message) | Self::MalformedResponse(message)
            | Self::TimedOut(message) | Self::Answered { message, .. } => f.write_str(message),
        }
    }
}
