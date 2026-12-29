use super::EstateFormatError;
use std::fmt;

impl fmt::Display for EstateFormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MigrationRequired { cause, .. } => write!(f, "{cause}"),
            Self::BelowCompiledFloor { found, floor } => write!(
                f,
                "estate format {found} is below this build's compiled migration floor {floor}"
            ),
            Self::Unsupported { found, current } => {
                write!(f, "estate format {found} is not directly supported by GLK {current}")
            }
            Self::Storage(reason) => write!(f, "estate format storage failure: {reason}"),
        }
    }
}
