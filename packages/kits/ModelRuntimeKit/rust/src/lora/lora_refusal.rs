use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoraRefusal {
    MalformedBaseManifest { reason: String },
    MissingAdapterId { package: String },
    MalformedManifest { adapter: String, reason: String },
    BaseChecksumMismatch { adapter: String, expected: String, found: String },
    ProjectionListMismatch { adapter: String, expected: Vec<String>, found: Vec<String> },
    TensorNamesMismatch { adapter: String, missing: Vec<String>, unexpected: Vec<String> },
    ShapeMismatch { adapter: String, tensor: String, expected: Vec<usize>, found: Vec<usize> },
    UnsupportedDType { adapter: String, tensor: String, dtype: String },
    RankMismatch { adapter: String, tensor: String, rank: u32 },
    TensorSizeMismatch { adapter: String, tensor: String },
    MalformedTensorFile { adapter: String, reason: String },
    AdapterNotInstalled { adapter: String },
    NoAdapter { request_id: Uuid },
    ResourceDenied { adapter: String },
    AdapterInputInStep { input: String },
}
