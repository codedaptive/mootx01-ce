//! Why a manager-lane transport call produced no reply.

/// `TooLarge`: the reply body was over `ManagerLaneReplyCap::LIMIT`, by its announced
/// length or by what arrived; the client reports it as `BadResponse`. `Io`: no connection,
/// a timeout, an I/O error or a malformed reply head; the client reports `Unreachable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerLaneTransportError {
    TooLarge,
    Io,
}
