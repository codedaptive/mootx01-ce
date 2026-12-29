import Foundation

/// The tunnel counts by review and lifecycle state, over every tunnel row,
/// tombstoned rows included.
///
/// `retired`, `endorsed` and `contested` count the rows whose
/// `operationalBitmap` carries that bit; a row can carry several. `proposed`,
/// `superseded` and `withdrawn` count the rows whose lifecycle bits (3-5)
/// decode to that `TunnelLifecycle`; `withdrawn` is the decoded state, so it
/// counts raw 3 and every undeclared raw 4-7. Active rows are not counted.
public struct TunnelStateCounts: Sendable, Equatable {
    /// Rows carrying `Tunnel.isRetiredBit`.
    public let retired: Int
    /// Rows carrying `Tunnel.isEndorsedBit`.
    public let endorsed: Int
    /// Rows carrying `Tunnel.isContestedBit`.
    public let contested: Int
    /// Rows whose lifecycle raw is 1 (`.proposed`).
    public let proposed: Int
    /// Rows whose lifecycle raw is 2 (`.superseded`).
    public let superseded: Int
    /// Rows whose lifecycle decodes to `.withdrawn`: raw 3, or any raw 4-7.
    public let withdrawn: Int

    /// The counts, one per state.
    public init(retired: Int, endorsed: Int, contested: Int, proposed: Int, superseded: Int, withdrawn: Int) {
        self.retired = retired
        self.endorsed = endorsed
        self.contested = contested
        self.proposed = proposed
        self.superseded = superseded
        self.withdrawn = withdrawn
    }
}
