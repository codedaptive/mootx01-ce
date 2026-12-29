use super::{AuditEntry, GSetAuditLog};

#[cfg(feature = "serde-support")]
impl serde::Serialize for GSetAuditLog {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut sorted: Vec<&AuditEntry> = self.entries.values().collect();
        sorted.sort_by_key(|a| a.id);
        let mut state = s.serialize_struct("GSetAuditLog", 1)?;
        state.serialize_field("entries", &sorted)?;
        state.end()
    }
}
