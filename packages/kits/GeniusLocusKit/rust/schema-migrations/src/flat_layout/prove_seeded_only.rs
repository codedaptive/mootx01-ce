use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_catalog::{EstateBackend, EstateManifestEncryption, EstateRecord};
use genius_locus_kit::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource;
use genius_locus_kit::EstateOpenPosture;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::{Estate, IdentityPosture};
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, SqliteStorage, Storage,
};

use super::seeded_only_verdict::seeded_only_verdict;
use super::{CandidateProof, FlatLayoutMigration, ReclaimRefusal};

impl FlatLayoutMigration {
    /// Proves whether the catalog estate of `record` holds only the product's
    /// seeded charters.
    ///
    /// Only charter drawers, facts and tunnels sourced from them, and the
    /// default wings' hint rooms may exist, and the diary must be empty.
    /// Anything else is `UserContent`; an estate that is not SQLite, is absent
    /// or empty, has a rollback journal beside it, or cannot be opened or read
    /// is `Unreadable`.
    ///
    /// The estate is admitted without activation and attached frozen, so its
    /// main file and any existing `-wal` keep their bytes; an empty `-wal` or a
    /// `-shm` may appear. The admission opens ciphertext with the key file
    /// beside the database, read only: an absent or unusable key file is
    /// `Unreadable`, and no key or backup record is written. `now_ms` is epoch
    /// milliseconds. A storage close failure is reported on stderr and does not
    /// change the proof.
    pub fn prove_seeded_only(
        record: &EstateRecord,
        owner_identifier: &str,
        now_ms: i64,
    ) -> CandidateProof {
        let verdict = admit_candidate(record).and_then(|storage| {
            let storage: Arc<dyn Storage> = Arc::new(storage);
            let verdict = read_verdict(&storage, owner_identifier, now_ms);
            if let Err(error) = storage.close() {
                eprintln!("closing the catalog estate after the check: {error}");
            }
            verdict
        });
        match verdict {
            Ok(None) => CandidateProof::SeededOnly,
            Ok(Some(refusal)) => CandidateProof::Refused(refusal),
            Err(detail) => CandidateProof::Refused(ReclaimRefusal::Unreadable(detail)),
        }
    }
}

fn admit_candidate(record: &EstateRecord) -> Result<SqliteStorage, String> {
    if record.backend != EstateBackend::Sqlite {
        return Err("the catalog candidate is not a SQLite estate".into());
    }
    let manifest = EstateOpenPosture::manifest_encryption_of(record).map_err(|error| error.to_string())?;
    let database = record.database_path();
    let mut journal = database.clone().into_os_string();
    journal.push("-journal");
    if Path::new(&journal).symlink_metadata().is_ok() {
        return Err(format!("a rollback journal sits beside the catalog estate at {}", database.display()));
    }
    let mut configuration = EstateConfiguration::new(
        Default::default(),
        BackendConfiguration::Sqlite { path: database.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    configuration.encryption_config = candidate_encryption(&database, manifest)?;
    SqliteStorage::admit(configuration)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("the catalog estate at {} is absent", database.display()))
}

fn candidate_encryption(
    database: &Path,
    manifest: Option<EstateManifestEncryption>,
) -> Result<EstateEncryptionConfig, String> {
    match detect_estate_file_state(database) {
        EstateFileState::Absent | EstateFileState::Empty => {
            Err(format!("the catalog estate at {} is absent or empty", database.display()))
        }
        _ if manifest == Some(EstateManifestEncryption::Off) => Ok(EstateEncryptionConfig::off()),
        EstateFileState::Plaintext | EstateFileState::Ciphertext => Ok(EstateEncryptionConfig::plaintext()),
    }
}

fn read_verdict(
    storage: &Arc<dyn Storage>,
    owner_identifier: &str,
    now_ms: i64,
) -> Result<Option<ReclaimRefusal>, String> {
    let store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_storage(Arc::clone(storage), now_ms, None, true).map_err(|error| error.to_string())?,
    );
    let estate = Estate::open_with_policy(
        Arc::clone(&store),
        OwnerCredentials::new(owner_identifier),
        IdentityPosture::Off,
        true,
    )
    .map_err(|error| error.to_string())?;
    estate.install_fact_derivation_acceptance_source(Some(Arc::new(GlkFactDerivationAcceptanceSource::new(
        Arc::clone(storage),
    ))));
    seeded_only_verdict(store.as_ref()).map_err(|error| error.to_string())
}
