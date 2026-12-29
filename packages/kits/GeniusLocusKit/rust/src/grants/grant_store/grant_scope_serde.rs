// grant_scope_serde.rs — Serialize and Deserialize for GrantScope in the
// type-tagged wire form (`wire_form.rs`).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::grant::GrantScope;
use super::wire_form::require_keys;

impl Serialize for GrantScope {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        match self {
            GrantScope::WholeEstate => {
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry("type", "wholeEstate")?;
                m.end()
            }
            GrantScope::Wing(name) => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "wing")?;
                m.serialize_entry("name", name)?;
                m.end()
            }
            GrantScope::Room(name) => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "room")?;
                m.serialize_entry("name", name)?;
                m.end()
            }
            GrantScope::LatticeSubtree { udc_code } => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "latticeSubtree")?;
                m.serialize_entry("udc_code", udc_code)?;
                m.end()
            }
            GrantScope::SingleRow(id) => {
                let mut m = s.serialize_map(Some(2))?;
                m.serialize_entry("type", "singleRow")?;
                m.serialize_entry("id", &id.to_string())?;
                m.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for GrantScope {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::{self, MapAccess, Visitor};
        struct ScopeVisitor;
        impl<'de> Visitor<'de> for ScopeVisitor {
            type Value = GrantScope;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "a GrantScope JSON map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<GrantScope, A::Error> {
                let mut type_tag: Option<String> = None;
                let mut name: Option<String> = None;
                let mut udc_code: Option<String> = None;
                let mut id: Option<String> = None;
                let mut seen: Vec<String> = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type"     => { type_tag = Some(map.next_value()?); }
                        "name"     => { name = Some(map.next_value()?); }
                        "udc_code" => { udc_code = Some(map.next_value()?); }
                        "id"       => { id = Some(map.next_value()?); }
                        other      => return Err(de::Error::unknown_field(other, &["type", "name", "udc_code", "id"])),
                    }
                    seen.push(key);
                }
                let tag = type_tag.ok_or_else(|| de::Error::missing_field("type"))?;
                match tag.as_str() {
                    "wholeEstate" => {
                        require_keys(&seen, &[], &tag)?;
                        Ok(GrantScope::WholeEstate)
                    }
                    "wing" | "room" => {
                        require_keys(&seen, &["name"], &tag)?;
                        let name = name.ok_or_else(|| de::Error::missing_field("name"))?;
                        Ok(if tag == "wing" { GrantScope::Wing(name) } else { GrantScope::Room(name) })
                    }
                    "latticeSubtree" => {
                        require_keys(&seen, &["udc_code"], &tag)?;
                        Ok(GrantScope::LatticeSubtree {
                            udc_code: udc_code.ok_or_else(|| de::Error::missing_field("udc_code"))?,
                        })
                    }
                    "singleRow" => {
                        require_keys(&seen, &["id"], &tag)?;
                        let id_str = id.ok_or_else(|| de::Error::missing_field("id"))?;
                        let uuid = Uuid::parse_str(&id_str).map_err(de::Error::custom)?;
                        // Only the lowercase hyphenated spelling both writers
                        // print: `Uuid::parse_str` also reads braced, URN and
                        // unhyphenated spellings that Swift's parser refuses.
                        if uuid.to_string() != id_str {
                            return Err(de::Error::custom(format!(
                                "singleRow id '{id_str}' is not a lowercase hyphenated UUID"
                            )));
                        }
                        Ok(GrantScope::SingleRow(uuid))
                    }
                    other => Err(de::Error::unknown_variant(
                        other,
                        &["wholeEstate","wing","room","latticeSubtree","singleRow"],
                    )),
                }
            }
        }
        d.deserialize_map(ScopeVisitor)
    }
}
