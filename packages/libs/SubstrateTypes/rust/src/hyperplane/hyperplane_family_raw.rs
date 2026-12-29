use super::Hyperplane;

/// The wire form of `HyperplaneFamily`, decoded before its rules are
/// checked. Each plane decodes through `Hyperplane`'s own checks.
#[cfg(feature = "serde-support")]
#[derive(serde::Deserialize)]
pub(super) struct HyperplaneFamilyRaw {
    #[serde(rename = "blockIndex")]
    pub(super) block_index: usize,
    #[serde(rename = "inputBitLength")]
    pub(super) input_bit_length: usize,
    pub(super) planes: Vec<Hyperplane>,
}
