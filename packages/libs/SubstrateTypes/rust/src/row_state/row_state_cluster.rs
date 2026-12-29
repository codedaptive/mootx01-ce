/// The three lifecycle clusters a [`RowState`](super::RowState) belongs to, per the
/// scale-gapped raw layout of `RowState`. Membership is a single
/// shift-and-mask on the state raw: `cluster(s) = (s >> 4) & 0x3`.
/// This is the canonical partition every consumer that needs an
/// active-vs-retired view must derive from — never a hand-rolled
/// raw-value boundary (the gap states 4–15 / 20–31 / 34+ are
/// undefined and a magic boundary misclassifies any state added
/// there).
///
///   A — active / becoming   (currently believed: Active, Pending,
///                            Contested, Accepted)
///   B — superseded / historical (retired but revivable: Superseded,
///                            Decayed, Withdrawn, Expired)
///   C — terminal             (retired, non-revivable: Rejected,
///                            Tombstoned)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RowStateCluster {
    /// Active / becoming — the currently-believed cluster.
    A = 0,
    /// Superseded / historical — retired, revivable.
    B = 1,
    /// Terminal — retired, non-revivable.
    C = 2,
}
