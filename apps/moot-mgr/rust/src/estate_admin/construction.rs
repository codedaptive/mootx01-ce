// `EstateAdmin`'s constructors and builder steps, and the cache configuration it resolves
// from the environment.

use std::collections::HashMap;
use std::path::PathBuf;

use genius_locus_kit::{EstateCoordinator, EstateLifetime};
use persistence_kit::cache_config::EstateCacheConfig;
use persistence_kit::InstallKeyBackup;

use super::EstateAdmin;
use crate::new_estate_posture::NewEstatePostureSource;

/// The default cache ceiling for a live estate when the environment does not
/// override it: 64 MiB of hot-tier LRU, a sane working-set ceiling for an
/// interactive single-estate resident host: large enough that the recall hot
/// path stays in-cache, small enough to bound RSS.
const DEFAULT_CACHE_CEILING_BYTES: i64 = 64 * 1024 * 1024;

/// Highest sensitivity level eligible for the cache. Level 2 is the maximum the
/// cache contract permits — `EstateCacheConfig` hard-clamps Secret (level 3) out
/// regardless.
const DEFAULT_CACHE_SENSITIVITY_THRESHOLD: i32 = 2;

impl EstateAdmin {
    /// Create an admin engine with the cache-ON default resolved from the
    /// environment. `estates_directory` is the filesystem directory for
    /// SQLite-backed estate stores (created on demand at provision time).
    /// `identity_folder` holds federating identity keys at
    /// `<folder>/<estate uuid>.key`; InMemory estates never touch it.
    pub fn new(
        estates_directory: impl Into<String>,
        identity_folder: impl Into<PathBuf>,
    ) -> Self {
        Self::with_cache_config(
            estates_directory,
            identity_folder,
            Self::resolve_cache_config(),
        )
    }

    /// Create an admin engine with an explicit cache config (tests pin behaviour
    /// here, e.g. `EstateCacheConfig::disabled()`). `identity_folder` holds
    /// federating identity keys at `<folder>/<estate uuid>.key`; InMemory
    /// estates never touch it.
    pub fn with_cache_config(
        estates_directory: impl Into<String>,
        identity_folder: impl Into<PathBuf>,
        cache_config: EstateCacheConfig,
    ) -> Self {
        let estates_directory: String = estates_directory.into();
        EstateAdmin {
            coordinator: EstateCoordinator::new().with_identity_folder(identity_folder.into()),
            hosted: HashMap::new(),
            // A sibling of the estates directory (not inside it: this engine owns that
            // folder's contents), so a bare engine writes no backup record into the
            // user's home. A resident host passes its own choice through
            // `with_install_key_backup_choice`.
            install_key_backup: Some(InstallKeyBackup::Directory(PathBuf::from(format!(
                "{estates_directory}.key-backup"
            )))),
            estates_directory,
            cache_config,
            lifetime: EstateLifetime::Durable,
            posture_source: NewEstatePostureSource::Encrypted,
        }
    }

    /// Choose the provision lifetime for test support only. `Ephemeral` keeps identity
    /// keys in memory so tests write no durable identity. Compiled only under `cfg(test)`
    /// or the off-by-default `test-support` feature; the default is `Durable`
    /// (S-348 R2, S-359).
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_lifetime(mut self, lifetime: EstateLifetime) -> Self {
        self.lifetime = lifetime;
        self
    }

    /// Name where a new SQLite estate reads its encryption posture from. The engine
    /// resolves it at each create (`NewEstatePostureSource::resolve`).
    pub fn with_posture_source(mut self, source: NewEstatePostureSource) -> Self {
        self.posture_source = source;
        self
    }

    /// Name the backup location of the estates directory's install key. An encrypted
    /// create loads the key against it and, when it creates the first key, writes the
    /// key's backup record there.
    pub fn with_install_key_backup(self, backup: InstallKeyBackup) -> Self {
        self.with_install_key_backup_choice(Some(backup))
    }

    /// Set the backup location, or `None` for the product location
    /// (`InstallKeyBackup::platform_default()`, resolved when an encrypted create needs it).
    /// The resident host passes its configured choice through here.
    pub(crate) fn with_install_key_backup_choice(
        mut self,
        backup: Option<InstallKeyBackup>,
    ) -> Self {
        self.install_key_backup = backup;
        self
    }

    /// Resolve the cache configuration from the process environment.
    ///
    /// The hot cache is ON by default for the live resident host. The
    /// environment can override:
    ///   - `MOOTX01_ESTATE_CACHE=0` (or `false`/`off`/`disabled`/`no`) → cache
    ///     OFF. Any other value (or an unset variable) leaves the cache ON.
    ///   - `MOOTX01_ESTATE_CACHE_BYTES=<int>` → override the byte ceiling.
    ///     Non-integer or absent values fall back to `DEFAULT_CACHE_CEILING_BYTES`.
    ///
    /// Reading the environment here is a one-shot configuration read at engine
    /// construction, not a per-operation clock call — it does not violate the
    /// determinism rule (no time read; the value is frozen at construction).
    pub fn resolve_cache_config() -> EstateCacheConfig {
        let enabled = match std::env::var("MOOTX01_ESTATE_CACHE") {
            Ok(v) => !matches!(
                v.to_lowercase().as_str(),
                "0" | "false" | "off" | "disabled" | "no"
            ),
            // Unset → cache ON (the default).
            Err(_) => true,
        };
        let ceiling = std::env::var("MOOTX01_ESTATE_CACHE_BYTES")
            .ok()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(DEFAULT_CACHE_CEILING_BYTES);
        EstateCacheConfig::new(enabled, ceiling, DEFAULT_CACHE_SENSITIVITY_THRESHOLD)
    }

    /// The resolved cache config this engine applies to every estate it
    /// provisions. Exposed so a test can assert the resolved default is enabled
    /// with the expected ceiling.
    pub fn resolved_cache_config(&self) -> &EstateCacheConfig {
        &self.cache_config
    }
}
