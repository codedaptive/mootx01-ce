use super::LocusKitError;

impl std::fmt::Display for LocusKitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LocusKitError::DatabaseUnavailable(msg) => {
                write!(f, "DatabaseUnavailable: {}", msg)
            }
            LocusKitError::MigrationRequired { stored, required } => write!(
                f, "LocusKit schema {stored} is older than the current {required}; run mootx01 upgrade"
            ),
            LocusKitError::Storage(e) => write!(f, "DatabaseUnavailable: {}", e),
            LocusKitError::DrawerNotFound { id } => {
                write!(f, "DrawerNotFound: id='{}'", id)
            }
            LocusKitError::TunnelNotFound { id } => {
                write!(f, "TunnelNotFound: id='{}'", id)
            }
            LocusKitError::DiaryEntryNotFound { id } => {
                write!(f, "DiaryEntryNotFound: id='{}'", id)
            }
            LocusKitError::RecallTraceItemNotFound { id } => {
                write!(f, "RecallTraceItemNotFound: id='{}'", id)
            }
            LocusKitError::SqliteError(msg) => {
                write!(f, "SqliteError: {}", msg)
            }
            LocusKitError::SchemaTooNew { found, expected } => {
                write!(f, "SchemaTooNew: found={} expected={}", found, expected)
            }
            LocusKitError::InvalidContent(msg) => {
                write!(f, "InvalidContent: {}", msg)
            }
            LocusKitError::DisciplineViolation { from, to, reason } => {
                write!(
                    f,
                    "DisciplineViolation: from={} to={} reason='{}'",
                    from, to, reason
                )
            }
            LocusKitError::CorruptStoredValue {
                table,
                column,
                stored_text,
            } => write!(
                f,
                "CorruptStoredValue: table='{}' column='{}' stored_text='{}'",
                table, column, stored_text
            ),
            LocusKitError::NotSupported(msg) => {
                write!(f, "NotSupported: {}", msg)
            }
            LocusKitError::WithdrawnDatasetHandle { dataset_id } => {
                write!(f, "WithdrawnDatasetHandle: dataset_id='{}'", dataset_id)
            }
            LocusKitError::TunnelNoLongerProposed { id } => {
                write!(f, "TunnelNoLongerProposed: id='{}'", id)
            }
            LocusKitError::CanonicalPayloadNeedsUpgrade(msg) => {
                write!(f, "CanonicalPayloadNeedsUpgrade: {}", msg)
            }
            LocusKitError::HlcCounterExhausted => {
                write!(f, "HlcCounterExhausted: the estate clock cannot draw another stamp")
            }
        }
    }
}
