use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Source {
    pub(crate) record: String,
    pub(crate) asset_sha256: String,
}
