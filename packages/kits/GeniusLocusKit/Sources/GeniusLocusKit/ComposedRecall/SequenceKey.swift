import LocusKit

/// What a sequence orders rows by.
public enum SequenceKey: Sendable, Equatable, Codable {
    /// Event time; ties by id ascending.
    case eventTime
    /// Position along the chains `kind` tunnels form among the rows (a
    /// tunnel's target comes before its source); rows on no chain fall
    /// back to event time.
    case chainPosition(kind: TunnelKind)
}
