use genius_locus_kit::estate_format::{EstateFormatVersion, MigrationRequiredCause};

use crate::{MigrationChainError, StampAdmission};

pub fn admit_stamp(
    stamp: Option<EstateFormatVersion>,
    floor: Option<EstateFormatVersion>,
    admitted: bool,
    chain_reaches_current: bool,
) -> Result<StampAdmission, MigrationChainError> {
    let current = EstateFormatVersion::CURRENT;
    let found = stamp.ok_or(MigrationChainError::MigrationRequired {
        cause: MigrationRequiredCause::Unstamped,
    })?;
    if found == current {
        return Ok(StampAdmission::Current);
    }
    if found > current {
        return Err(MigrationChainError::UnsupportedFuture { found, current });
    }
    if let Some(floor) = floor.filter(|floor| found < *floor) {
        return Err(MigrationChainError::BelowCompiledFloor { found, floor });
    }
    if !admitted {
        return Err(MigrationChainError::MigrationRequired {
            cause: MigrationRequiredCause::FormatStamp { stored: found, required: current },
        });
    }
    if !chain_reaches_current {
        return Err(MigrationChainError::NoHistoricalMigrationsCompiled { found, current });
    }
    Ok(StampAdmission::Historical { found })
}
