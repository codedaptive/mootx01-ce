// estate_database_state_display.rs: the display text of `EstateDatabaseState`.

use super::EstateDatabaseState;

/// The state as refusal reasons name it, e.g. "backing database is neither new
/// nor current: stamped 1.17". The shared vector
/// `Tests/Conformance/estate_database_state_display_vectors.json` pins every
/// case.
impl std::fmt::Display for EstateDatabaseState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::New(_) => f.write_str("new"),
            Self::NotAnEstate => f.write_str("not an estate (tables but no PersistenceKit ledger)"),
            Self::MigrationRequired => f.write_str("estate format stamp missing; run mootx01 upgrade"),
            Self::Stamped(version) => write!(f, "stamped {version}"),
        }
    }
}
