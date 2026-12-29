//! The size cap on every manager-lane reply body. The lane's replies are small JSON
//! objects (an exchange id and server-first message, a server-final message and token, a
//! ping result, a refusal code), so a body past the cap is not the daemon's answer; reading
//! it whole would let whatever holds the port make moot-mgr buffer without bound.

/// The namespace for the cap; it has no values.
pub(crate) enum ManagerLaneReplyCap {}

impl ManagerLaneReplyCap {
    /// 16 KiB: far above any lane reply, small enough to hold in memory.
    pub(crate) const LIMIT: usize = 16_384;
}
