// grant_lifetime_serde.rs — Serialize and Deserialize for GrantLifetime in the
// type-tagged wire form (`wire_form.rs`).

use serde::{Deserialize, Serialize};
use persistence_kit::timestamp::{format_iso8601, parse_iso8601};
use substrate_types::epoch_millis::epoch_millis_from_secs;

use super::super::grant::GrantLifetime;
use super::unix_seconds::millis_to_unix_secs;
use super::wire_form::require_keys;

impl Serialize for GrantLifetime {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        match self {
            GrantLifetime::Permanent => {
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry("type", "permanent")?;
                m.end()
            }
            GrantLifetime::Until(t) => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "until")?;
                // The deadline at the millisecond the codec keeps, as the
                // codec's canonical text (`Grant::stored_instant` is the
                // in-memory twin, applied at issue).
                m.serialize_entry("deadline", &format_iso8601(epoch_millis_from_secs(*t)))?;
                m.end()
            }
            GrantLifetime::DecayWindow { seconds } => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "decayWindow")?;
                m.serialize_entry("seconds", seconds)?;
                m.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for GrantLifetime {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::{self, MapAccess, Visitor};
        struct LifetimeVisitor;
        impl<'de> Visitor<'de> for LifetimeVisitor {
            type Value = GrantLifetime;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "a GrantLifetime JSON map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<GrantLifetime, A::Error> {
                let mut type_tag: Option<String> = None;
                let mut deadline: Option<String> = None;
                let mut seconds: Option<i64> = None;
                let mut seen: Vec<String> = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type"     => { type_tag = Some(map.next_value()?); }
                        "deadline" => { deadline = Some(map.next_value()?); }
                        "seconds"  => { seconds = Some(map.next_value()?); }
                        other      => return Err(de::Error::unknown_field(other, &["type", "deadline", "seconds"])),
                    }
                    seen.push(key);
                }
                let tag = type_tag.ok_or_else(|| de::Error::missing_field("type"))?;
                match tag.as_str() {
                    "permanent" => {
                        require_keys(&seen, &[], &tag)?;
                        Ok(GrantLifetime::Permanent)
                    }
                    "until" => {
                        require_keys(&seen, &["deadline"], &tag)?;
                        let text = deadline.ok_or_else(|| de::Error::missing_field("deadline"))?;
                        // Canonical text only: the instant must print back to
                        // the same bytes, so both ports read one text per instant.
                        let ms = parse_iso8601(&text)
                            .filter(|ms| format_iso8601(*ms) == text)
                            .ok_or_else(|| de::Error::custom(format!(
                                "until deadline '{text}' is not YYYY-MM-DDTHH:MM:SS.fffZ"
                            )))?;
                        Ok(GrantLifetime::Until(millis_to_unix_secs(ms)))
                    }
                    "decayWindow" => {
                        require_keys(&seen, &["seconds"], &tag)?;
                        Ok(GrantLifetime::DecayWindow {
                            seconds: seconds.ok_or_else(|| de::Error::missing_field("seconds"))?,
                        })
                    }
                    other => Err(de::Error::unknown_variant(
                        other,
                        &["permanent","until","decayWindow"],
                    )),
                }
            }
        }
        d.deserialize_map(LifetimeVisitor)
    }
}
