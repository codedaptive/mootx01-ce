// SplitRule: where a sequence splits its rows into units.

use locus_kit::tunnel_operational::TunnelKind;
use serde::{Deserialize, Serialize};

use super::tunnel_kind_raw;

/// Where a sequence splits its rows into units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SplitRule {
    /// One unit holding every row.
    Whole {},
    /// A new unit when a row's event time is more than `seconds` after the
    /// previous row's.
    TimeGap { seconds: i64 },
    /// A new unit when no `kind` tunnel (either direction) joins a row to the
    /// previous row.
    ChainBreak {
        #[serde(with = "tunnel_kind_raw")]
        kind: TunnelKind,
    },
    /// A new unit when a row's room (wing and room name) differs from the
    /// previous row's.
    RoomChange {},
}
