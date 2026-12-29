//! EstateConfiguration's `queue_sibling`: the per-estate queue database beside the estate's own file.

use super::derive_queue_sibling_id::derive_queue_sibling_id;
use super::{BackendConfiguration, EstateConfiguration};
use crate::error::{StorageError, StorageResult};

impl EstateConfiguration {
    /// Derive a sibling `EstateConfiguration` pointing at a per-estate queue
    /// database file beside the estate's own database file.
    ///
    /// The sibling file is named `<estate-stem>.<filename>` (e.g. for estate
    /// `<dir>/<uuid>.sqlite` and filename `"queue.sqlite"` the result is
    /// `<dir>/<uuid>.queue.sqlite`). This guarantees cross-estate isolation:
    /// two estates in the same directory produce DIFFERENT sibling paths, so
    /// one estate's encode/dreaming queue is never accessible to another estate's
    /// workers. Within the same estate, the path is deterministic across
    /// processes — all processes that open the same estate file share exactly
    /// one queue file.
    ///
    /// # Backend behaviour
    ///
    /// - `Sqlite { path, busy_timeout_secs }` — returns a new `Sqlite` config
    ///   at `<estate-dir>/<estate-stem>.<filename>`, preserving `busy_timeout_secs`
    ///   and carrying the same `encryption_config`.
    /// - `InMemory` — returns an InMemory config. The queue is ephemeral
    ///   alongside the ephemeral estate, which is correct for testing and
    ///   transient session estates.
    /// - `Postgresql {... }` — **not implemented**. The queue sibling is SQLite-first;
    ///   this branch returns `StorageError::FeatureGated` with a clear message, so a
    ///   caller relying on a Postgres-backed queue learns immediately rather than
    ///   receiving a silently wrong or half-initialised configuration.
    ///
    /// # Estate-id derivation
    ///
    /// The sibling's `estate_id` is derived deterministically from this
    /// estate's `estate_id` and the `filename` parameter using an XOR-fold.
    /// The fold mixes the filename's UTF-8 bytes into a 16-byte tag, then
    /// XORs that tag with the estate UUID bytes. This guarantees:
    /// - Distinct from the parent — the XOR is never an identity for any
    ///   non-empty filename (the tag has at least one non-zero byte).
    /// - Deterministic — same estate UUID + same filename → same sibling UUID.
    /// - No random minting — `Uuid::new_v4()` is never called on this path.
    pub fn queue_sibling(&self, filename: &str) -> StorageResult<EstateConfiguration> {
        let sibling_id = derive_queue_sibling_id(self.estate_id, filename);

        match &self.backend {
            BackendConfiguration::Sqlite { path, busy_timeout_secs } => {
                // Derive the per-estate sibling filename from the estate's own
                // file stem so two estates in the same directory never share a
                // queue file (recall-driven dreaming isolation correctness).
                // Estate: <dir>/<stem>.sqlite → sibling: <dir>/<stem>.<filename>
                // E.g. <dir>/abc123.sqlite + "queue.sqlite" → <dir>/abc123.queue.sqlite
                let estate_path = std::path::Path::new(path);
                let stem = estate_path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let per_estate_filename = if stem.is_empty() {
                    filename.to_owned()
                } else {
                    format!("{}.{}", stem, filename)
                };
                let parent = estate_path
                    .parent()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let sibling_path = if parent.is_empty() {
                    per_estate_filename
                } else {
                    format!("{}/{}", parent, per_estate_filename)
                };
                Ok(EstateConfiguration {
                    estate_id: sibling_id,
                    backend: BackendConfiguration::Sqlite {
                        path: sibling_path,
                        busy_timeout_secs: *busy_timeout_secs,
                    },
                    encryption_config: self.encryption_config.clone(),
                    cache_config: self.cache_config.clone(),
                    novel_token_tagger: self.novel_token_tagger,
                    residency_hint: self.residency_hint,
                    install_key_backup: self.install_key_backup.clone(),
                    sqlite_cache_size: self.sqlite_cache_size,
                    sqlite_temp_store: self.sqlite_temp_store,
                    sqlite_synchronous: self.sqlite_synchronous,
                })
            }

            BackendConfiguration::InMemory => {
                Ok(EstateConfiguration {
                    estate_id: sibling_id,
                    backend: BackendConfiguration::InMemory,
                    encryption_config: self.encryption_config.clone(),
                    cache_config: self.cache_config.clone(),
                    novel_token_tagger: self.novel_token_tagger,
                    residency_hint: self.residency_hint,
                    install_key_backup: self.install_key_backup.clone(),
                    sqlite_cache_size: self.sqlite_cache_size,
                    sqlite_temp_store: self.sqlite_temp_store,
                    sqlite_synchronous: self.sqlite_synchronous,
                })
            }

            BackendConfiguration::Postgresql { .. } => {
                // Not implemented: a PostgreSQL queue sibling needs coordination
                // primitives beyond a simple file-sibling. One database is one estate,
                // so a sibling would need a database of its own named from the
                // parent's connection string. Queue storage is SQLite-only for now.
                // Fail loud so a caller depending on a Postgres queue learns
                // immediately, rather than receiving a silently wrong or
                // half-initialised configuration.
                Err(StorageError::FeatureGated {
                    feature: "a queue sibling is not implemented for the PostgreSQL backend; \
                              use a SQLite or InMemory estate \
                              for per-estate queue configuration."
                        .to_owned(),
                })
            }
        }
    }
}
