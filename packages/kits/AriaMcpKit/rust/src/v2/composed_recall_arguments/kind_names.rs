use locus_kit::tunnel_operational::TunnelKind;

/// The tunnel kinds by their wire name, the snake_case relationship
/// vocabulary `moot_link_memories` takes (one name per `TunnelKind`, no
/// aliases).
pub const KIND_NAMES: &[(&str, TunnelKind)] = &[
    ("supersedes", TunnelKind::Supersedes),
    ("references", TunnelKind::References),
    ("blocks", TunnelKind::Blocks),
    ("validates", TunnelKind::Validates),
    ("contradicts", TunnelKind::Contradicts),
    ("derives_from", TunnelKind::DerivesFrom),
    ("covers", TunnelKind::Covers),
    ("elaborates", TunnelKind::Elaborates),
    ("responds_to", TunnelKind::RespondsTo),
    ("parent", TunnelKind::Parent),
];
