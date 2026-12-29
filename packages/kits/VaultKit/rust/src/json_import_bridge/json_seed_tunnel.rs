use locus_kit::tunnel_operational::TunnelKind;

/// One validated tunnel from the seed file's `tunnels` array. `from`/`to`
/// are guaranteed by the validator to resolve to record ids in the same
/// file; `kind` is a member of the closed `TunnelKind` vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonSeedTunnel {
    pub from: String,
    pub to: String,
    pub kind: TunnelKind,
    /// Optional label; `None` gets the same "source -> target" fill-in the
    /// palace lane applies (I-5), resolved at import time when endpoint
    /// locations are known.
    pub label: Option<String>,
}
