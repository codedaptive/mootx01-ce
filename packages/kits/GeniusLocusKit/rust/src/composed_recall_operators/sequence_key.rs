// SequenceKey: what a sequence orders rows by.

use locus_kit::tunnel_operational::TunnelKind;
use serde::{Deserialize, Serialize};

use super::tunnel_kind_raw;

/// What a sequence orders rows by.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SequenceKey {
    /// Event time; ties by id ascending.
    EventTime {},
    /// Position along the chains `kind` tunnels form among the rows (a
    /// tunnel's target comes before its source); rows on no chain fall back
    /// to event time.
    ChainPosition {
        #[serde(with = "tunnel_kind_raw")]
        kind: TunnelKind,
    },
}
