// impl Deserialize for RawObject: keeps the first of duplicate keys, each value as raw text.

use std::collections::HashSet;
use std::fmt;

use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};
use serde::Deserialize;
use serde_json::value::RawValue;

use super::RawObject;

impl<'de> Deserialize<'de> for RawObject {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = RawObject;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawObject, A::Error> {
                let mut seen = HashSet::new();
                let mut out = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    if seen.contains(&key) {
                        map.next_value::<IgnoredAny>()?;
                    } else {
                        seen.insert(key.clone());
                        out.push((key, map.next_value::<Box<RawValue>>()?));
                    }
                }
                Ok(RawObject(out))
            }
        }
        d.deserialize_map(V)
    }
}
