use std::{collections::BTreeSet, path::Path};

use super::{ModelPackageDescriptor, RuntimeFailure};
use crate::is_digest::is_digest;

impl ModelPackageDescriptor {
    pub fn validate_identity(&self) -> Result<(),RuntimeFailure> {
        if self.checkpoint_revision.is_empty() || self.architecture.is_empty() || self.precision.is_empty()
            || self.backend_abi.is_empty() || self.adapter_version.is_empty() || self.supported_task_kinds.is_empty()
            || !self.has_ascii_identity_sets()
            || self.input_limit == 0|| self.estimated_peak_bytes <= 0 || self.installed_bytes < 0
            || self.assets.iter().map(|asset|&asset.name).collect::<BTreeSet<_>>().len()!=self.assets.len()
            || self.assets.iter().any(|asset| asset.name.is_empty() || !Path::new(&asset.path).is_absolute()
                || asset.bytes < 0 || !is_digest(&asset.sha256))
            || self.assets.iter().try_fold(0i64,|sum,asset|sum.checked_add(asset.bytes))!=Some(self.installed_bytes)
            || (!self.tokenizer_hash.is_empty() && !is_digest(&self.tokenizer_hash))
            || self.package_id != self.derived_package_id()? { return Err(RuntimeFailure::UnsupportedPackage); }
        Ok(())
    }
}
