// EstateCatalogError: the catalog's failures and their text.

use std::fmt;
use std::path::PathBuf;

/// Failures of the catalog. Every case names the file or estate involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateCatalogError {
    /// `estatecatalog.json` could not be read or was not valid JSON of the expected shape.
    UnreadableCatalog { path: PathBuf, detail: String },
    /// `estatecatalog.json` could not be written.
    UnwritableCatalog { path: PathBuf, detail: String },
    /// The catalog lists no estates.
    EmptyCatalog { path: PathBuf },
    /// A name that is not a valid estate name (empty, `.`, `..`, or containing a path separator).
    InvalidName(String),
    /// A record with this name is already registered.
    DuplicateName(String),
    /// No record with this name is registered.
    UnknownName(String),
    /// The inspected record is not registered, or its lexically normalised
    /// directory or full backend differs from the receiver's registered record.
    /// Only the name and the two directories are carried, never backend credentials:
    /// `expected_directory` is the inspected record's directory and
    /// `actual_directory` the registered record's, both as held; the normalised
    /// keys are only compared.
    RecordMismatch { name: String, expected_directory: PathBuf, actual_directory: PathBuf },
    /// The active estate (index zero) cannot be removed; make another active first.
    CannotRemoveActive(String),
    /// Removing this registered estate would leave the catalog with no registered
    /// record; a transient record at the head does not count.
    CannotRemoveLastRegistered(String),
    /// The default estate (index zero) is always mounted and cannot be unmounted.
    CannotUnmountDefault(String),
    /// `--db <value>` named an estate that is not registered and gave no path.
    UnregisteredWithoutPath(String),
    /// The operation exists in the interface but does nothing in this version.
    NotAvailableInThisVersion { operation: String },
    /// `estate.json` is missing, unreadable, or names a different estate.
    UnreadableEstateManifest { path: PathBuf, detail: String },
    /// A pre-catalog estate's database is at `flat`, directly in the
    /// configuration directory, and `mootx01 upgrade` has not adopted it.
    MigrationRequired { flat: PathBuf },
    /// Something is at the estate's database path (a file, a directory or a
    /// symbolic link, dangling or not), so its manifest is kept.
    DatabaseFilePresent { path: PathBuf },
    /// The estate is not a SQLite estate, so the files in its directory cannot
    /// show whether it holds data; its manifest is kept.
    NotSqliteEstate(String),
    InsideInstallTree { path: PathBuf, tree: PathBuf },
}

impl fmt::Display for EstateCatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use EstateCatalogError::*;
        match self {
            UnreadableCatalog { path, detail } =>
                write!(f, "estate catalog at {} is unreadable: {detail}", path.display()),
            UnwritableCatalog { path, detail } =>
                write!(f, "estate catalog at {} could not be written: {detail}", path.display()),
            EmptyCatalog { path } => write!(f, "estate catalog at {} lists no estates", path.display()),
            InvalidName(name) => write!(f, "'{name}' is not a valid estate name"),
            DuplicateName(name) => write!(f, "an estate named '{name}' is already registered"),
            UnknownName(name) => write!(f, "no estate named '{name}' is registered"),
            RecordMismatch { name, expected_directory, actual_directory } =>
                write!(f, "estate '{name}' does not match the inspected record (expected directory: {}, registered directory: {}); the manifest is kept",
                       expected_directory.display(), actual_directory.display()),
            CannotRemoveActive(name) =>
                write!(f, "'{name}' is the active estate and cannot be removed; activate another estate first"),
            CannotRemoveLastRegistered(name) =>
                write!(f, "cannot remove '{name}': it is the only registered estate"),
            CannotUnmountDefault(name) =>
                write!(f, "'{name}' is the default estate and is always mounted; it cannot be unmounted"),
            UnregisteredWithoutPath(value) =>
                write!(f, "'{value}' is not a registered estate; an unregistered estate needs a path (<dir>/{value})"),
            NotAvailableInThisVersion { operation } => write!(f, "{operation} is not available in this version"),
            UnreadableEstateManifest { path, detail } =>
                write!(f, "estate manifest at {} is unreadable: {detail}", path.display()),
            MigrationRequired { flat } =>
                write!(f, "a pre-catalog estate at {} is not adopted into the catalog; run mootx01 upgrade with the estate stopped",
                       flat.display()),
            DatabaseFilePresent { path } =>
                write!(f, "the estate database at {} is present; the manifest is kept", path.display()),
            NotSqliteEstate(name) =>
                write!(f, "'{name}' is not a SQLite estate; the manifest is kept"),
            InsideInstallTree { path, tree } =>
                write!(f, "refused: {} is inside {}, which uninstall removes; choose a path outside it",
                       path.display(), tree.display()),
        }
    }
}

impl std::error::Error for EstateCatalogError {}
