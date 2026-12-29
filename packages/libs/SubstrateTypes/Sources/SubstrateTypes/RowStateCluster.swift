// RowStateCluster.swift

import Foundation

/// The three lifecycle clusters a `RowState` belongs to, per the
/// scale-gapped raw layout of `RowState`. Membership is a single
/// shift-and-mask on the state raw: `cluster(s) = (s >> 4) & 0x3`.
/// This is the canonical partition every consumer that needs an
/// active-vs-retired view must derive from — never a hand-rolled
/// raw-value boundary (the gap states 4–15 / 20–31 / 34+ are
/// undefined and a magic boundary misclassifies any state added
/// there).
///
///   A — active / becoming   (currently believed: active, pending,
///                            contested, accepted)
///   B — superseded / historical (retired but revivable: superseded,
///                            decayed, withdrawn, expired)
///   C — terminal             (retired, non-revivable: rejected,
///                            tombstoned)
public enum RowStateCluster: UInt8, Sendable, Codable, CaseIterable {
    /// Active / becoming — the currently-believed cluster.
    case a = 0
    /// Superseded / historical — retired, revivable.
    case b = 1
    /// Terminal — retired, non-revivable.
    case c = 2

    /// `true` when this is the believed/active cluster (A). Every
    /// other cluster is a retired lifecycle stage.
    public var isActive: Bool { self == .a }
}
