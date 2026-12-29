use genius_locus_kit_migrations::ReclaimRefusal;

use super::*;

#[derive(Debug)]
pub(crate) enum StepRefusal {
    Quiesce,
    PostureRefused(genius_locus_kit::EstatePostureMismatch),
    EstateNeedsUpgrade { name: String, cause: String },
    UnsupportedSchema { found: i32 },
    SchemaVersionMismatch { expected: i32, found: i32 },
    NotAnEstate,
    DefaultEstateMissing,
    FlatLayoutConflict { flat: PathBuf, catalog: PathBuf, reason: Option<ReclaimRefusal> },
    FlatLayoutKeyConflict { destination: PathBuf },
    #[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows owner-only pass refuses an owner"))]
    NotOwnedByRunner { path: PathBuf },
    #[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows owner-only pass refuses a volume"))]
    VolumeKeepsNoAccessLists { path: PathBuf },
    #[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows owner-only pass refuses a redirected file"))]
    Redirected { path: PathBuf },
    Invariant(String),
}

impl std::fmt::Display for StepRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PostureRefused(mismatch) => mismatch.fmt(f),
            Self::Quiesce => f.write_str("the resident daemon could not be quiesced"),
            Self::EstateNeedsUpgrade { name, cause } =>
                write!(f, "estate {name} needs upgrade: {cause}; run mootx01 upgrade"),
            Self::UnsupportedSchema { found } => write!(f,
                "refused: this estate is at LocusKit schema {found}.\n    This build upgrades schema {} (CE 1.0.35/1.0.37) and serves schema {}; nothing was changed.\n    A pre-release development estate at 11–18 is moved to a supported version by the schema surgery script, not by this build; a newer estate needs a newer build.",
                locus_kit_schema_migrations::SUPPORTED_UPGRADE_FLOOR, locus_kit::schema::SCHEMA_VERSION),
            Self::SchemaVersionMismatch { expected, found } =>
                write!(f, "expected LocusKit schema {expected} after the hop, found {found}"),
            Self::NotAnEstate => f.write_str(
                "refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed"),
            Self::DefaultEstateMissing => f.write_str("the catalog names no default estate; nothing was changed"),
            Self::FlatLayoutConflict { flat, catalog, reason } => write!(f,
                "two default estates found and nothing was changed.\n    flat:    {}\n    catalog: {}\n    {}\n    Move or remove one of them, then run the command again",
                flat.display(), catalog.display(), reason.as_ref().map(|reason| format!("{reason}.")).unwrap_or_default()),
            Self::FlatLayoutKeyConflict { destination } => write!(f,
                "the key held for {} cannot be shown to be this estate's; the flat estate was not moved", destination.display()),
            Self::NotOwnedByRunner { path } => write!(f,
                "refused: {} belongs to another account, not the one running this upgrade; nothing was changed. Run `mootx01 upgrade` as the account that owns the estate.",
                path.display()),
            Self::VolumeKeepsNoAccessLists { path } => write!(f,
                "refused: {} is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).",
                path.display()),
            Self::Redirected { path } => write!(f,
                "refused: {} is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.",
                path.display()),
            Self::Invariant(message) => f.write_str(message),
        }
    }
}
