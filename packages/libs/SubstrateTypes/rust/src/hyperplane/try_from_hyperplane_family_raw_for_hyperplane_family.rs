use super::hyperplane_family_raw::HyperplaneFamilyRaw;
use super::HyperplaneFamily;

/// Deserialization refuses a block index of 4 or more, a plane count other
/// than 64, or a plane whose width differs from `input_bit_length`, with an
/// error instead of panicking as `new` does: the data comes from outside the
/// process.
#[cfg(feature = "serde-support")]
impl TryFrom<HyperplaneFamilyRaw> for HyperplaneFamily {
    type Error = String;

    fn try_from(raw: HyperplaneFamilyRaw) -> Result<Self, Self::Error> {
        if raw.block_index >= 4 {
            return Err("blockIndex must be 0...3".into());
        }
        if raw.planes.len() != 64 {
            return Err("family requires exactly 64 planes".into());
        }
        if raw.planes.iter().any(|p| p.bit_length != raw.input_bit_length) {
            return Err("every plane's bitLength must equal inputBitLength".into());
        }
        Ok(Self {
            block_index: raw.block_index,
            input_bit_length: raw.input_bit_length,
            planes: raw.planes,
        })
    }
}
