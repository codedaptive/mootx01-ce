use crate::estate_format::EstateFormatVersion;

use super::NewEstateDatabase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateDatabaseState {
    New(NewEstateDatabase),
    NotAnEstate,
    MigrationRequired,
    Stamped(EstateFormatVersion),
}
