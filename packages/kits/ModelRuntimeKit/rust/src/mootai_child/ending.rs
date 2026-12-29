#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ending {
    Death,
    Watchdog,
    ProtocolFault,
}
