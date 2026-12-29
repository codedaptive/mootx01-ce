use super::*;

/// Decode and authorize queued records, retaining IDs for per-peer accounting
/// and confirmation. An undecodable payload or authorizer error stays queued.
pub(super) fn authorized_outbox_batch(manifest: &SyncManifest, entries: &[FedOutboxEntry]) -> Vec<(Uuid, SyncRecord)> {
    let mut batch = Vec::new();
    for entry in entries {
        let record = match serde_json::from_slice::<SyncRecord>(&entry.payload) {
            Ok(record) => record,
            Err(e) => {
                eprintln!("[federation] push: decode outbox payload failed for entry {} — skipping: {}", entry.id, e);
                continue;
            }
        };
        match manifest.authorize_outbound(record) {
            Ok(record) => batch.push((entry.id, record)),
            Err(e) => {
                eprintln!("[federation] push: outbound authorizer failed for entry {}; the entry stays queued: {e:?}", entry.id);
            }
        }
    }
    batch
}
