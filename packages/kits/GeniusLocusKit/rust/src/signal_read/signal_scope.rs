// signal_read/signal_scope.rs — SignalScope and its one-key wire shape.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Wire shape: exactly one of estate:true, wing:id or room:id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalScope { Estate, Wing(String), Room(String) }
impl Serialize for SignalScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::Estate => map.serialize_entry("estate", &true)?,
            Self::Wing(id) => map.serialize_entry("wing", id)?,
            Self::Room(id) => map.serialize_entry("room", id)?,
        }
        map.end()
    }
}
impl<'de> Deserialize<'de> for SignalScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let map = value.as_object().filter(|m| m.len() == 1)
            .ok_or_else(|| serde::de::Error::custom("Signal scope requires exactly one scope key"))?;
        match map.iter().next() {
            Some((key, serde_json::Value::Bool(true))) if key == "estate" => Ok(Self::Estate),
            Some((key, serde_json::Value::String(id))) if key == "wing" => Ok(Self::Wing(id.clone())),
            Some((key, serde_json::Value::String(id))) if key == "room" => Ok(Self::Room(id.clone())),
            _ => Err(serde::de::Error::custom("Invalid signal scope")),
        }
    }
}
