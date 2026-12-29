use super::hyperplane_raw::HyperplaneRaw;
use super::Hyperplane;

/// Deserialization refuses masks of unequal length or masks too short for
/// `bit_length` with an error instead of panicking as `new` does: the data
/// comes from outside the process.
#[cfg(feature = "serde-support")]
impl TryFrom<HyperplaneRaw> for Hyperplane {
    type Error = String;

    fn try_from(raw: HyperplaneRaw) -> Result<Self, Self::Error> {
        if raw.positive_mask.len() != raw.negative_mask.len() {
            return Err("positiveMask and negativeMask must have equal length".into());
        }
        if raw.bit_length.div_ceil(64) > raw.positive_mask.len() {
            return Err("masks must cover bitLength".into());
        }
        Ok(Self {
            positive_mask: raw.positive_mask,
            negative_mask: raw.negative_mask,
            bit_length: raw.bit_length,
        })
    }
}
