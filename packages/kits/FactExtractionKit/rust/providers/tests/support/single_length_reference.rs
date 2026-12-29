use serde::{Deserialize, Deserializer};
use std::path::Path;

#[derive(Deserialize)]
pub(crate) struct SingleLengthReference {
    pub labels: Vec<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub label_texts: Vec<String>,
    pub temperature: f64,
    pub length: usize,
    pub spans: Vec<ReferenceSpan>,
}

#[derive(Deserialize)]
pub(crate) struct ReferenceSpan {
    pub row_id: String,
    pub span_index: usize,
    pub text: String,
    pub input_ids: Vec<u32>,
    pub probabilities: Vec<f64>,
}

#[derive(Deserialize)]
struct PackageReceipt {
    reference_spans: Option<usize>,
}

fn null_as_empty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    Ok(Option::<Vec<String>>::deserialize(deserializer)?.unwrap_or_default())
}

pub(crate) fn parse(bytes: &[u8]) -> serde_json::Result<SingleLengthReference> {
    serde_json::from_slice(bytes)
}

pub(crate) fn load_reference(directory: &Path) -> (SingleLengthReference, usize) {
    let reference = parse(&std::fs::read(directory.join("reference.json")).expect("reference.json"))
        .expect("single-length reference shape");
    let receipt = match std::fs::read(directory.join("package_receipt.json")) {
        Ok(bytes) => Some(serde_json::from_slice::<PackageReceipt>(&bytes).expect("package receipt shape")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("package receipt: {error}"),
    };
    let expected = receipt.and_then(|receipt| receipt.reference_spans).unwrap_or(reference.spans.len());
    (reference, expected)
}
