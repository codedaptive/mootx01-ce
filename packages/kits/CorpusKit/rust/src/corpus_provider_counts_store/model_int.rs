// model_int.rs: `CorpusProviderCountsStore::model_int`, the model registry of the v4 term pair.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};

impl CorpusProviderCountsStore {
    /// The model → integer registry for the v4 pair. In-code and
    /// deterministic — the identical table ships in both ports; the integer
    /// doubles as the dictionary bitmask's bit index. Unknown models error
    /// rather than auto-assigning (extending the registry is a deliberate,
    /// reviewed act; derived rows are rebuildable via the reindex latch).
    pub(super) fn model_int(model_id: &str) -> CorpusKitResult<i64> {
        match model_id {
            "random-indexing-v1" => Ok(0),
            "random-indexing-int8-2048-v1" => Ok(4),
            "random-indexing-int8-512-v1" => Ok(5),
            "ppmi-v1" => Ok(1), // retired family; the bit stays reserved
            "lsa-v1" => Ok(2),
            "nmf-v1" => Ok(3), // retired family; the bit stays reserved
            other => Err(CorpusKitError::ModelUnavailable(format!(
                "modelID '{other}' is not in the counts model registry — add it (both ports) \
                 before persisting term payloads for it"
            ))),
        }
    }
}
