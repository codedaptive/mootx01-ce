// db/tests' one shared support file (small-files rule 4): it holds every helper those test files use, which takes it past 150 lines.
use super::*;

pub(super) struct Scratch {
    pub(super) dir: PathBuf,
    _guard: Option<MutexGuard<'static, ()>>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if self._guard.is_some() {
            EstateCatalog::set_configuration_directory_override(None);
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Scratch {
    /// The install-key backup folder for this scratch configuration. The
    /// library creates it 0700 on first use. Tests never pass
    /// `InstallKeyBackup::platform_default()`: it names the real $HOME.
    pub(super) fn backup(&self) -> InstallKeyBackup {
        InstallKeyBackup::Directory(self.dir.join("key-backup"))
    }

    /// The per-user identity folder for this scratch configuration: the
    /// folder `run()` passes to `delete`, under the configuration directory.
    /// Tests leave it absent, plant a key in it, or obstruct the folder to
    /// prove a UUID read never contacts identity custody.
    pub(super) fn identity_folder(&self) -> PathBuf {
        self.dir.join(moot_product_identity::storage::IDENTITY_FOLDER)
    }
}

/// `db create` as the pre-password tests drove it: tiers left sealed
/// (`--no-sensitive-tiers`), the configuration directory the scratch
/// override names, the scratch backup folder, notices discarded.
pub(super) fn make(s: &Scratch, value: &str, no_encrypt: bool, now_millis: i64) -> Result<(), String> {
    let data_dir = EstateCatalog::configuration_directory();
    create(value, no_encrypt, now_millis, &data_dir, || Ok(s.backup()), TierEntry::Sealed, &mut io::sink())
}

/// Store `password` as this install's secret-tier password.
pub(super) fn set_secret(data_dir: &Path, password: &str) {
    let mut hashes = sensitivity_hashes::load(data_dir).unwrap();
    hashes.set_tier(SensitivityTier::Secret, TierHash::for_password(password).unwrap());
    sensitivity_hashes::save(data_dir, &hashes).unwrap();
}

/// A reader that answers `password` once.
pub(super) fn answer(password: &'static str) -> impl FnOnce(&str) -> io::Result<String> {
    move |_| Ok(password.to_string())
}

/// A reader that must not be reached: the refusal came before any prompt.
pub(super) fn never(prompt: &str) -> io::Result<String> {
    panic!("unexpected password prompt: {prompt}")
}

/// Scripted answers for a multi-prompt flow; running out is an error, so
/// an unexpected extra prompt fails the command rather than hanging.
pub(super) fn script(answers: &[&str]) -> VecDeque<String> {
    answers.iter().map(|a| a.to_string()).collect()
}

pub(super) fn reader(answers: &mut VecDeque<String>) -> impl FnMut(&str) -> io::Result<String> + '_ {
    move |_| answers.pop_front().ok_or_else(|| io::Error::other("no scripted answer left"))
}

pub(super) fn verifies(data_dir: &Path, tier: SensitivityTier, password: &'static str) -> bool {
    unlock_authority::verify_owner(tier, data_dir, answer(password)).is_ok()
}

/// Explicit-directory operations never read or override the catalog's
/// configuration directory, so their scratch files need no configuration lock.
/// The name carries a fresh UUID beside the pid: a reused pid must not land
/// on a path whose key backup an earlier run left behind.
pub(super) fn scratch_directory(tag: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("mootx01-db-{tag}-{}-{}", std::process::id(), uuid::Uuid::new_v4()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = std::fs::canonicalize(&dir).unwrap();
    Scratch { dir, _guard: None }
}

pub(super) fn configuration(tag: &str) -> Scratch {
    let guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut scratch = scratch_directory(tag);
    EstateCatalog::set_configuration_directory_override(Some(scratch.dir.clone()));
    scratch._guard = Some(guard);
    scratch
}

/// Entries in the scratch backup folder. An absent folder holds none.
pub(super) fn backup_entries(s: &Scratch) -> usize {
    std::fs::read_dir(s.dir.join("key-backup")).map(|entries| entries.count()).unwrap_or(0)
}

/// The permission bits of `path`: `0o600` for an owner-only key file.
#[cfg(unix)]
pub(super) fn mode_of(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// Set the permission bits of `path`.
#[cfg(unix)]
pub(super) fn chmod(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// An empty directory standing in for an estate directory that has no key yet.
pub(super) fn key_directory(s: &Scratch) -> PathBuf {
    let directory = s.dir.join("estate");
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

/// The estate's UUID as its database's manifest holds it. The test opens the
/// store itself, so the reader under test is not its own witness.
pub(super) fn manifest_uuid(s: &Scratch, record: &EstateRecord) -> Uuid {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: record.database_path().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(s.backup());
    let store = SqliteDrawerStore::from_path_with_config(config, 0, None).unwrap();
    Uuid::parse_str(&store.read_manifest().unwrap().estate_uuid).unwrap()
}

/// Plant `estate_id`'s identity key through the real store, as a federating
/// open leaves it: the identity folder 0700, the file `<uuid>.key` 0600 with
/// its 32-byte seed. Returns the key file's path.
pub(super) fn plant_identity_key(s: &Scratch, estate_id: Uuid) -> PathBuf {
    let key = SigningKey::from_bytes(&[0x5a; 32]);
    FileEstateIdentityKeyStore::new(s.identity_folder()).store_private_key(&key, estate_id).unwrap();
    let path = s.identity_folder().join(format!("{estate_id}.key"));
    assert_eq!(std::fs::read(&path).unwrap().len(), 32, "setup: the planted key is 32 bytes");
    #[cfg(unix)]
    assert_eq!(mode_of(&path), 0o600, "setup: the planted key is owner-only");
    path
}

/// Makes `path` owner-only again when the test ends, so the scratch tree
/// can be removed even if an assertion fails while it is read-only.
#[cfg(unix)]
pub(super) struct OwnerOnlyOnDrop(pub(super) PathBuf);

#[cfg(unix)]
impl Drop for OwnerOnlyOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
    }
}

/// Snapshot backup record names and bytes, not merely the record count.
pub(super) fn backup_bytes(directory: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut records: Vec<_> = std::fs::read_dir(directory).unwrap().map(|entry| {
        let path = entry.unwrap().path();
        (PathBuf::from(path.file_name().unwrap()), std::fs::read(path).unwrap())
    }).collect();
    records.sort_by(|a, b| a.0.cmp(&b.0));
    records
}

/// The restored-key notice for a recreated `db.key`, exactly as `create` writes it: one
/// line, with its newline.
pub(super) const RESTORED_NOTICE: &str = "Restored the estate key from an existing key backup.\n";

/// The notice for a repaired `db.key`, exactly as `install` writes it: one
/// line, with its newline.
pub(super) const UNUSABLE_NOTICE: &str = "db.key was unusable. It was replaced with the estate key from the key backup.\n";

/// Settles both tier passwords, so `create` with `TierEntry::NotTerminal`
/// writes no tier notice. A sealed tier writes its own notice to the same
/// buffer the restored-key tests read, so those tests need both tiers settled.
pub(super) fn set_both_tiers(data_dir: &Path) {
    let mut hashes = sensitivity_hashes::load(data_dir).unwrap();
    hashes.set_tier(SensitivityTier::Restricted, TierHash::for_password("restricted").unwrap());
    hashes.set_tier(SensitivityTier::Secret, TierHash::for_password("owner").unwrap());
    sensitivity_hashes::save(data_dir, &hashes).unwrap();
}

/// Leaves the backup record for the estate directory `databases/work` and no
/// estate directory, so `create("work")` finds no directory and has to
/// restore the key from the record. Returns the planted key.
pub(super) fn plant_backup_record_for_work(s: &Scratch) -> Vec<u8> {
    let dir = s.dir.join("databases").join("work");
    std::fs::create_dir_all(&dir).unwrap();
    let planted = provide_install_key(&dir.join(EstateCatalogNames::DATABASE), None, &s.backup()).unwrap().key;
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(backup_entries(s), 1, "setup: only the backup record survives");
    planted
}

/// A scratch configuration whose catalog file already exists.
pub(super) fn established(tag: &str) -> Scratch {
    let s = configuration(tag);
    EstateCatalog::open().unwrap();
    s
}

/// The catalog file's bytes: any registration changes them.
pub(super) fn catalog_bytes() -> Vec<u8> {
    std::fs::read(EstateCatalog::catalog_path()).unwrap()
}

/// Registers `name` at `directory` as an earlier registration would, without
/// touching the directory.
pub(super) fn register_record(name: &str, directory: &Path) {
    EstateCatalog::open().unwrap().register(name, directory, EstateBackend::Sqlite).unwrap();
}

/// `db create` through the trapped backup resolver. Returns the result and
/// how many times the resolver ran.
pub(super) fn create_trapped(value: &str, no_encrypt: bool) -> (Result<(), String>, u32) {
    let data_dir = EstateCatalog::configuration_directory();
    let calls = Cell::new(0);
    let result = create(
        value,
        no_encrypt,
        0,
        &data_dir,
        || {
            calls.set(calls.get() + 1);
            Err("trap: the backup resolver must not run here".to_string())
        },
        TierEntry::Sealed,
        &mut io::sink(),
    );
    (result, calls.get())
}
