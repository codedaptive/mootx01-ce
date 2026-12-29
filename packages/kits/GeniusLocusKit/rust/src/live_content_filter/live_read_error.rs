// live_content_filter/live_read_error.rs — LiveReadError, why a filtered
// nearest read failed.

use corpus_kit::CorpusKitError;
use synapsekit::SynapseKitError;

/// Why a filtered nearest read failed: the store read, or CorpusKit's
/// tombstone read.
#[derive(Debug)]
pub enum LiveReadError {
    Vector(SynapseKitError),
    Tombstones(CorpusKitError),
}

impl std::fmt::Display for LiveReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Vector(e) => write!(f, "vector store read failed: {e:?}"),
            Self::Tombstones(e) => write!(f, "CorpusKit tombstone read failed: {e}"),
        }
    }
}

impl std::error::Error for LiveReadError {}
