use super::GeniusLocusKitError;

pub(crate) enum SubjectBackfillStop {
    Unavailable(String),
    Failed(GeniusLocusKitError),
}
