//! `ArcticHead`: one head of an Arctic manifest.
use serde::Deserialize;

/// One head of an Arctic manifest: its labels in output order and its kind
/// (`multilabel` sigmoid or `categorical` softmax).
#[derive(Clone, Debug, Deserialize)]
pub struct ArcticHead {
    pub labels: Vec<String>,
    pub kind: String,
}
