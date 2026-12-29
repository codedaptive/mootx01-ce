use super::MatrixRecordError;

impl std::fmt::Display for MatrixRecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Storage(error) => error.fmt(f),
            Self::Corrupt(detail) => write!(f, "corrupt matrix record: {detail}"),
            Self::WorkingSetLimit(detail) => write!(f, "matrix working set limit: {detail}"),
            Self::PublicationConflict => f.write_str("matrix publication conflict"),
            Self::SourceChanged => f.write_str("matrix source changed"),
            Self::MaintenanceUnavailable => f.write_str("matrix maintenance unavailable"),
            Self::Cancelled => f.write_str("matrix refresh cancelled"),
            Self::ThreadUnavailable(detail) => {
                write!(f, "matrix refresh thread unavailable: {detail}")
            }
        }
    }
}
