//! Serde for a list of `TunnelKind`s as raw integers.

use locus_kit::tunnel_operational::TunnelKind;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub fn serialize<S: Serializer>(kinds: &[TunnelKind], s: S) -> Result<S::Ok, S::Error> {
    kinds.iter().map(|k| k.raw_value()).collect::<Vec<i64>>().serialize(s)
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<TunnelKind>, D::Error> {
    Vec::<i64>::deserialize(d)?
        .into_iter()
        .map(|raw| {
            if TunnelKind::ALL.iter().any(|k| k.raw_value() == raw) {
                Ok(TunnelKind::from_raw(raw))
            } else {
                Err(serde::de::Error::custom(format!("unknown tunnel kind {raw}")))
            }
        })
        .collect()
}
