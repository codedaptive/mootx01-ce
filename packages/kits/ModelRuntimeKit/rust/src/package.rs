use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs::File, io::Read};
use sha2::{Digest,Sha256};

mod canonical_json;
mod decode_json;
mod derived_package_id;
mod deserialize_bytes;
mod deserialize_limit;
mod validate_identity;
mod model_locations;
#[cfg(test)]
mod derived_package_id_tests;
#[cfg(test)]
mod deserialize_bytes_tests;
#[cfg(test)]
mod deserialize_limit_tests;
#[cfg(test)]
mod validate_identity_tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeFailure {
    UnsupportedPackage, AssetMismatch, UnavailableBackend, ResourceDenied,
    Cancelled, DeadlineExceeded, InferenceFailed, RequestLimitExceeded, MalformedOutput,
    /// The request text or a label text holds a marker string the backend's
    /// prompt grammar reserves (for GLiClass: `<<LABEL>>`, `<<SEP>>`, `[CLS]`,
    /// `[SEP]`). The request is refused before tokenization.
    ReservedMarker,
}
// Prints the wire name (the Swift case name, e.g. `resourceDenied`): the same text as
// `runtime_failure_name` and Swift's `String(describing:)`. Debug keeps the Rust variant name.
impl std::fmt::Display for RuntimeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(crate::protocol::runtime_failure_name(self))
    }
}
impl std::error::Error for RuntimeFailure {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum RuntimeHostPolicy { Inline, Worker }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum RuntimePriority { Foreground, Background }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct ModelAsset {
    pub name: String, pub path: String, pub sha256: String,
    #[serde(deserialize_with = "deserialize_bytes::deserialize_bytes")]
    pub bytes: i64,
}
impl ModelAsset {
    /// Builds an asset from its name, path (expected absolute), lowercase hex SHA-256 digest, and size in bytes.
    /// The fields are stored as given; nothing is checked here. `validate_identity` and `validate_assets` perform the checks.
    pub fn new(name: impl Into<String>, path: impl Into<String>, sha256: impl Into<String>, bytes: i64) -> Self {
        Self { name:name.into(),path:path.into(),sha256:sha256.into(),bytes }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct ModelPackageDescriptor {
    #[serde(rename="packageID")]
    pub package_id: String, pub checkpoint_revision: String, pub assets: Vec<ModelAsset>,
    pub tokenizer_hash: String, pub architecture: String, pub precision: String,
    #[serde(rename="backendABI")]
    pub backend_abi: String, pub adapter_version: String,
    pub supported_task_kinds: BTreeSet<String>, pub languages: BTreeSet<String>,
    #[serde(deserialize_with = "deserialize_limit::deserialize_limit")]
    pub input_limit: usize,
    #[serde(deserialize_with = "deserialize_limit::deserialize_limit")]
    pub output_limit: usize,
    #[serde(deserialize_with = "deserialize_bytes::deserialize_bytes")]
    pub installed_bytes: i64,
    #[serde(deserialize_with = "deserialize_bytes::deserialize_bytes")]
    pub estimated_peak_bytes: i64,
}
impl ModelPackageDescriptor {
    /// Runs `validate_identity`, then reads each asset file at its `path` and checks its size and SHA-256 against the asset. Failure of `validate_identity` returns `UnsupportedPackage`.
    /// Files are streamed in 1 MiB chunks and reading stops with `AssetMismatch` as soon as a file exceeds the declared `bytes`. A file that cannot be opened or read, or whose size or digest differs, returns `AssetMismatch`.
    /// If `tokenizer_hash` is non-empty, some asset whose name contains "tokenizer" (ASCII case-insensitive) must carry that digest, otherwise `AssetMismatch`.
    pub fn validate_assets(&self) -> Result<(),RuntimeFailure> {
        self.validate_identity()?;
        for asset in &self.assets {
            let mut file=File::open(&asset.path).map_err(|_|RuntimeFailure::AssetMismatch)?;
            let mut count=0i64;let mut hasher=Sha256::new();let mut buffer=[0u8;1<<20];
            loop {
                let n=file.read(&mut buffer).map_err(|_|RuntimeFailure::AssetMismatch)?;
                if n==0 {break;}
                count+=n as i64;
                if count>asset.bytes {return Err(RuntimeFailure::AssetMismatch);}
                hasher.update(&buffer[..n]);
            }
            let digest:String=hasher.finalize().iter().map(|b|format!("{b:02x}")).collect();
            if count != asset.bytes || digest!=asset.sha256 { return Err(RuntimeFailure::AssetMismatch); }
        }
        if !self.tokenizer_hash.is_empty() && !self.assets.iter().any(|asset|
            asset.name.to_ascii_lowercase().contains("tokenizer") && asset.sha256==self.tokenizer_hash) {
            return Err(RuntimeFailure::AssetMismatch);
        }
        Ok(())
    }

    pub(crate) fn has_ascii_identity_sets(&self) -> bool {
        self.supported_task_kinds.iter().chain(&self.languages).all(|value| value.is_ascii())
    }
}
/// Returns the SHA-256 digest of `bytes` as 64 lowercase hex characters, computed by `substrate_kernel::sha256::hash`.
pub fn raw_digest(bytes:&[u8])->String {
    substrate_kernel::sha256::hash(bytes).iter().map(|b|format!("{b:02x}")).collect()
}
