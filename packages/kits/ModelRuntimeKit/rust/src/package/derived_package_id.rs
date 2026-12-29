use super::{canonical_json, raw_digest, ModelPackageDescriptor, RuntimeFailure};

impl ModelPackageDescriptor {
    pub fn derived_package_id(&self) -> Result<String,RuntimeFailure> {
        let mut assets:Vec<_>=self.assets.iter().collect();
        assets.sort_by(|a,b|a.name.as_bytes().cmp(b.name.as_bytes()));
        let identity_assets:Vec<_>=assets.iter().map(|asset|serde_json::json!({
            "name":asset.name,"sha256":asset.sha256,"bytes":asset.bytes
        })).collect();
        let value=serde_json::json!({
            "checkpointRevision":self.checkpoint_revision,
            "assets":identity_assets,
            "tokenizerHash":self.tokenizer_hash,
            "architecture":self.architecture,
            "precision":self.precision,
            "backendABI":self.backend_abi,
            "adapterVersion":self.adapter_version,
            "supportedTaskKinds":self.supported_task_kinds,
            "languages":self.languages,
            "inputLimit":self.input_limit,
            "outputLimit":self.output_limit,
            "installedBytes":self.installed_bytes,
            "estimatedPeakBytes":self.estimated_peak_bytes
        });
        Ok(raw_digest(&canonical_json::canonical_json(&value)))
    }
}
