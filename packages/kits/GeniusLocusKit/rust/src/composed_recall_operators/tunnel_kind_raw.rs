// Serde for a TunnelKind as its raw integer (the `with` module of the tunnel-kind fields).

use locus_kit::tunnel_operational::TunnelKind;
use serde::{Deserialize, Deserializer, Serializer};

pub fn serialize<S: Serializer>(kind: &TunnelKind, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_i64(kind.raw_value())
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<TunnelKind, D::Error> {
    let raw = i64::deserialize(d)?;
    if TunnelKind::ALL.iter().any(|k| k.raw_value() == raw) {
        Ok(TunnelKind::from_raw(raw))
    } else {
        Err(serde::de::Error::custom(format!("unknown tunnel kind {raw}")))
    }
}
