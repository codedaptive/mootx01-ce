use super::JevJudgeFailure;

/// A socket error as a failure class: a timeout, no network path, or another
/// transport failure named by its kind (never its message, which could carry
/// an address).
pub(super) fn io_failure(error: std::io::Error) -> JevJudgeFailure {
    use std::io::ErrorKind::*;
    match error.kind() {
        TimedOut | WouldBlock => JevJudgeFailure::Timeout,
        ConnectionRefused | ConnectionReset | ConnectionAborted | NotConnected | AddrNotAvailable
        | NetworkUnreachable | HostUnreachable | NetworkDown => JevJudgeFailure::Offline,
        kind => JevJudgeFailure::Transport(format!("io {kind:?}")),
    }
}
