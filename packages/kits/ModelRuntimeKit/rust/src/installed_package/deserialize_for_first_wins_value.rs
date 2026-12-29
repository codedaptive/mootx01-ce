use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use super::FirstWinsValue;

impl<'de> serde::Deserialize<'de> for FirstWinsValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Values;
        impl<'de> Visitor<'de> for Values {
            type Value = FirstWinsValue;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("a JSON value") }
            fn visit_bool<E>(self, v: bool) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::Bool(v))) }
            fn visit_i64<E>(self, v: i64) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::Number(v.into()))) }
            fn visit_u64<E>(self, v: u64) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::Number(v.into()))) }
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<FirstWinsValue, E> {
                Number::from_f64(v).map(|n| FirstWinsValue(Value::Number(n))).ok_or_else(|| E::custom("non-finite number"))
            }
            fn visit_str<E>(self, v: &str) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::String(v.into()))) }
            fn visit_string<E>(self, v: String) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::String(v))) }
            fn visit_unit<E>(self) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::Null)) }
            fn visit_none<E>(self) -> Result<FirstWinsValue, E> { Ok(FirstWinsValue(Value::Null)) }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<FirstWinsValue, A::Error> {
                let mut items = Vec::new();
                while let Some(FirstWinsValue(item)) = seq.next_element()? { items.push(item); }
                Ok(FirstWinsValue(Value::Array(items)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<FirstWinsValue, A::Error> {
                let mut object = Map::new();
                while let Some((key, FirstWinsValue(value))) = map.next_entry::<String, FirstWinsValue>()? {
                    object.entry(key).or_insert(value);
                }
                Ok(FirstWinsValue(Value::Object(object)))
            }
        }
        deserializer.deserialize_any(Values)
    }
}
