use super::sync_manifest::SyncManifest;

impl std::fmt::Debug for SyncManifest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncManifest")
            .field("kit_id", &self.kit_id)
            .field("schema_version", &self.schema_version)
            .field("zone_identifier", &self.zone_identifier)
            .field("tables", &self.tables)
            .field("post_apply_integrity_hook",
                   &self.post_apply_integrity_hook.as_ref().map(|_| "<hook>"))
            .finish()
    }
}
