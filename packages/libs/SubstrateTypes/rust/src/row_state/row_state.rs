/// The ten row states per cookbook §9.1 / §2.3 with explicit
/// scale-gapped raw values per the §2.8 verification table. The
/// cluster boundaries at 0 / 16 / 32 are chosen so cluster
/// membership is a single shift-and-mask:
/// `cluster(s) = (s >> 4) & 0x3`.
///
///   Cluster A (active / becoming):       Active=0, Pending=1,
///                                        Contested=2, Accepted=3
///   Cluster B (superseded / historical): Superseded=16, Decayed=17,
///                                        Withdrawn=18, Expired=19
///   Cluster C (terminal):                Rejected=32, Tombstoned=33
#[cfg_attr(feature = "serde-support", derive(serde_repr::Serialize_repr, serde_repr::Deserialize_repr))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RowState {
    /// Visible and current (most rows start here).
    Active     = 0,
    /// Freshly captured proposal awaiting confirmation.
    Pending    = 1,
    /// Multiple replicas disagree.
    Contested  = 2,
    /// Captured AND explicitly accepted (audit-grade).
    Accepted   = 3,
    /// Replaced by a successor row.
    Superseded = 16,
    /// Matrix decay reduced confidence below threshold.
    Decayed    = 17,
    /// Explicit retraction by user/agent.
    Withdrawn  = 18,
    /// TTL elapsed.
    Expired    = 19,
    /// Captured but explicitly rejected on review.
    Rejected   = 32,
    /// Hard-deleted (rare; legal compliance only).
    Tombstoned = 33,
}
