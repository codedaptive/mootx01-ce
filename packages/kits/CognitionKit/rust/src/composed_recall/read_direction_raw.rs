//! Serde for a `TunnelReadDirection` as its raw string (`outgoing`,
//! `incoming`, `both`).

use locus_kit::tunnel::TunnelReadDirection;
use serde::{Deserialize, Deserializer, Serializer};

pub fn serialize<S: Serializer>(direction: &TunnelReadDirection, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(match direction {
        TunnelReadDirection::Outgoing => "outgoing",
        TunnelReadDirection::Incoming => "incoming",
        TunnelReadDirection::Both => "both",
    })
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<TunnelReadDirection, D::Error> {
    match String::deserialize(d)?.as_str() {
        "outgoing" => Ok(TunnelReadDirection::Outgoing),
        "incoming" => Ok(TunnelReadDirection::Incoming),
        "both" => Ok(TunnelReadDirection::Both),
        other => Err(serde::de::Error::custom(format!("unknown tunnel read direction {other}"))),
    }
}
