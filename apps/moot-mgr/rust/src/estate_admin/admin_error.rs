// `AdminError`: the admin engine's structured error. Its rendering is admin_error_detail.rs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdminError {
    /// A request field failed validation. `detail` names the offending field.
    InvalidRequest { detail: String },
    /// A lifecycle verb named an estate UUID the engine is not hosting.
    UnknownEstate { uuid: String },
    /// GLK provision/lifecycle or backend construction failed. Carries the cause.
    EngineFailure { reason: String },
    /// The posture is encrypted and the estates directory's install key could not be
    /// obtained (a key file that is present but unusable, an occupied key path, an
    /// unusable backup record, a directory that holds an encrypted estate but no key, or a
    /// product backup location that cannot be resolved). `reason` is usually a
    /// PersistenceKit custody error's own text. Two reasons are written in this crate
    /// instead: the refusal of a load that restored from the backup (`obtain_directory_key`)
    /// and the guard for a key step that returned no key (`new_estate_key`).
    ///
    /// No estate file or manifest was created. The key step's custody writes (the key file
    /// and the backup record) are made by EstateEncryption and are not atomic: a failed or
    /// raced write while creating a key, recreating one from its backup, or backing one up
    /// can leave a key file (partial or complete) in place, and the next start or create
    /// reports its state with the library's fix-it (MOOT_MGR_SPEC §16). Those writes are
    /// PersistenceKit's `create_install_key` (a first key: the key file, then its record)
    /// and `load_install_key` (an absent key file recreated from its record, or a missing
    /// record written for a good key file); moot-mgr calls them and cannot make them
    /// atomic. The Swift port has no such case: a Keychain add is atomic, and a duplicate
    /// add adopts the existing item.
    EstateKeyUnavailable { reason: String },
    InsideInstallTree { refusal: genius_locus_kit::EstateCatalogError },
}
