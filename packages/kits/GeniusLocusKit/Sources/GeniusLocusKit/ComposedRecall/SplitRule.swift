import LocusKit

/// Where a sequence splits its rows into units.
public enum SplitRule: Sendable, Equatable, Codable {
    /// One unit holding every row.
    case whole
    /// A new unit when a row's event time, in whole epoch seconds, is more
    /// than `seconds` after the previous row's.
    case timeGap(seconds: Int)
    /// A new unit when no `kind` tunnel (either direction) joins a row to
    /// the previous row.
    case chainBreak(kind: TunnelKind)
    /// A new unit when a row's room (wing and room name) differs from the
    /// previous row's.
    case roomChange
}
