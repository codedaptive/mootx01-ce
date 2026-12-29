//! EstateConfiguration's constructors and its install-key backup builder.

use super::{BackendConfiguration, EstateConfiguration, NovelTokenTaggerChoice, ResidencyHint, SqliteSynchronous, SqliteTempStore};
use crate::cache_config::EstateCacheConfig;
use crate::encryption::EstateEncryptionConfig;
use crate::error::{StorageError, StorageResult};

impl EstateConfiguration {
    /// Construct an estate configuration with plaintext encryption, disabled
    /// cache, and the HMM novel-token tagger (the cross-platform default).
    /// Existing call sites compile and behave identically.
    pub fn new(estate_id: uuid::Uuid, backend: BackendConfiguration) -> Self {
        EstateConfiguration {
            estate_id,
            backend,
            encryption_config: EstateEncryptionConfig::plaintext(),
            cache_config: EstateCacheConfig::disabled(),
            novel_token_tagger: NovelTokenTaggerChoice::Hmm,
            residency_hint: ResidencyHint::default(),
            install_key_backup: None,
            sqlite_cache_size: None,
            sqlite_temp_store: SqliteTempStore::SqliteDefault,
            sqlite_synchronous: SqliteSynchronous::Normal,
        }
    }

    /// This configuration with `backup` as the install-key backup location
    /// (see `install_key_backup`). Tests and harness servers pass a folder
    /// inside their scratch directory.
    pub fn with_install_key_backup(mut self, backup: estate_encryption::InstallKeyBackup) -> Self {
        self.install_key_backup = Some(backup);
        self
    }

    /// Construct an estate configuration with an explicit novel-token tagger
    /// choice. Returns an error if `NlTagger` is requested on Rust (no
    /// NaturalLanguage framework is available — fail-closed).
    pub fn new_with_tagger(
        estate_id: uuid::Uuid,
        backend: BackendConfiguration,
        novel_token_tagger: NovelTokenTaggerChoice,
    ) -> StorageResult<Self> {
        if novel_token_tagger == NovelTokenTaggerChoice::NlTagger {
            return Err(StorageError::InvalidConfiguration {
                reason: "NovelTokenTaggerChoice::NlTagger is unavailable on Rust: \
                         the Apple NaturalLanguage framework is not present on non-Apple \
                         platforms. Use NovelTokenTaggerChoice::Hmm instead."
                    .to_owned(),
            });
        }
        Ok(EstateConfiguration {
            estate_id,
            backend,
            encryption_config: EstateEncryptionConfig::plaintext(),
            cache_config: EstateCacheConfig::disabled(),
            novel_token_tagger,
            residency_hint: ResidencyHint::default(),
            install_key_backup: None,
            sqlite_cache_size: None,
            sqlite_temp_store: SqliteTempStore::SqliteDefault,
            sqlite_synchronous: SqliteSynchronous::Normal,
        })
    }
}
