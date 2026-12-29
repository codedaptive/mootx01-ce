import LocusKit

/// One validated tunnel from the seed file's `tunnels` array. `from`/`to`
/// are guaranteed by the validator to resolve to record ids in the same
/// file; `kind` is a member of the closed `TunnelKind` vocabulary.
public struct JsonSeedTunnel: Sendable, Equatable {
    public var from: String
    public var to: String
    public var kind: TunnelKind
    /// Optional label; nil gets the same "source -> target" fill-in the
    /// palace lane applies (I-5: non-empty body), resolved at import time
    /// when endpoint locations are known.
    public var label: String?
}
