// retired_legacy_counts.rs: the owner upgrade entries over retired legacy counts.

use super::CorpusProviderCountsStore;
use crate::error::CorpusKitResult;

impl CorpusProviderCountsStore {
    /// Inspect raw maintained counts using the frozen retired-codec ownership rules.
    pub fn inspect_retired_legacy_counts(&self) -> CorpusKitResult<crate::CorpusCountsUpgradeReport> {
        crate::counts_upgrade::run(self.storage.as_ref(), false)
    }

    /// Delete only proven retired counts without raw exact-generation references.
    pub fn delete_retired_legacy_counts(&self) -> CorpusKitResult<crate::CorpusCountsUpgradeReport> {
        crate::counts_upgrade::run(self.storage.as_ref(), true)
    }
}
