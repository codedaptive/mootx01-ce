use super::{AuditEntry, GSetAuditLog};

// SECURITY NOTE: Duplicate ids must have identical content. This checks
// collisions, not hash authenticity: ids are writer-supplied and this
// layer has no SHA-256. Peer ingress must verify the content hash.
#[cfg(feature = "serde-support")]
impl<'de> serde::Deserialize<'de> for GSetAuditLog {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Helper {
            entries: Vec<AuditEntry>,
        }
        let h = Helper::deserialize(d)?;
        let mut log = GSetAuditLog::new();
        for entry in h.entries {
            log.add(entry).map_err(serde::de::Error::custom)?;
        }
        Ok(log)
    }
}
