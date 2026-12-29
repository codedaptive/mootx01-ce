#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EpReadyState {
    Ready,
    #[cfg_attr(
        not(any(windows, test)),
        allow(dead_code, reason = "constructed only by ready_state_from_raw, which builds on Windows and in tests")
    )]
    NotReady,
    #[cfg_attr(
        not(any(windows, test)),
        allow(dead_code, reason = "constructed only by ready_state_from_raw, which builds on Windows and in tests")
    )]
    NotPresent,
}
