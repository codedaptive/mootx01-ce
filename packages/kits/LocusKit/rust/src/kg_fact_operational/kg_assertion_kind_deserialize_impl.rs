use super::*;

impl<'de> serde::Deserialize<'de> for KGAssertionKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = crate::fact_query::swift_int(deserializer)?;
        if !(0..=3).contains(&raw) {
            return Err(serde::de::Error::custom(format!("assertion kind raw value {raw} is not 0...3")));
        }
        Ok(KGAssertionKind::from_raw(raw))
    }
}
