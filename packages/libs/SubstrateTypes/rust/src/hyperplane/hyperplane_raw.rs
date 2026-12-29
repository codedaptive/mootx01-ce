/// The wire form of `Hyperplane`, decoded before its rules are checked.
#[cfg(feature = "serde-support")]
#[derive(serde::Deserialize)]
pub(super) struct HyperplaneRaw {
    #[serde(rename = "positiveMask")]
    pub(super) positive_mask: Vec<u64>,
    #[serde(rename = "negativeMask")]
    pub(super) negative_mask: Vec<u64>,
    #[serde(rename = "bitLength")]
    pub(super) bit_length: usize,
}
