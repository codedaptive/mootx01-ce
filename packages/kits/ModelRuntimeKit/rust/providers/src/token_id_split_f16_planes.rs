use half::f16;
use model_runtime_kit::RuntimeFailure;

mod token_id_split_f16_planes_for_token_id_split;

/// Float16 planes of token ids for a model whose engine takes its ids as
/// float16 (the Neural Engine refuses int32 inputs). It lives here rather than
/// on `TokenIdSplit` itself because the core crate carries no float16 type and
/// this crate already depends on `half`. Swift twin:
/// `TokenIDSplit.float16Planes(_:)`.
pub trait TokenIdSplitF16Planes {
    /// The planes of `ids`, most significant first; each plane holds
    /// `ids.len()` values in id order. Every digit is at most 2047, which f16
    /// holds exactly. Returns `InferenceFailed` when any id is below 0 or past
    /// the form's bound, before any plane is made. Each digit converts by
    /// value, never `f16::from_bits`: a digit's u16 is an integer, not a
    /// float16 bit pattern.
    fn f16_planes(self, ids: &[i64]) -> Result<Vec<Vec<f16>>, RuntimeFailure>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use model_runtime_kit::TokenIdSplit;

    #[test]
    fn token_id_split_float16_planes() {
        use TokenIdSplit::{Base64, HiLo};
        let rows: [(TokenIdSplit, &[i64], Option<&[&[f32]]>); 15] = [
            (HiLo, &[0], Some(&[&[0.0], &[0.0]])),
            (HiLo, &[53], Some(&[&[0.0], &[53.0]])),
            (HiLo, &[119_546], Some(&[&[466.0], &[250.0]])),
            (HiLo, &[524_287], Some(&[&[2047.0], &[255.0]])),
            (HiLo, &[524_288], None),
            (HiLo, &[-1], None),
            (HiLo, &[], Some(&[&[], &[]])),
            (HiLo, &[0, 256, 119_546], Some(&[&[0.0, 1.0, 466.0], &[0.0, 0.0, 250.0]])),
            (HiLo, &[1, 524_288], None),
            (Base64, &[0], Some(&[&[0.0], &[0.0], &[0.0]])),
            (Base64, &[250_001], Some(&[&[61.0], &[2.0], &[17.0]])),
            (Base64, &[8_388_607], Some(&[&[2047.0], &[63.0], &[63.0]])),
            (Base64, &[8_388_608], None),
            (Base64, &[-1], None),
            (Base64, &[], Some(&[&[], &[], &[]])),
        ];
        for (form, ids, expected) in rows {
            let got = form
                .f16_planes(ids)
                .map(|planes| planes.iter().map(|plane| plane.iter().map(|v| v.to_f32()).collect::<Vec<_>>()).collect::<Vec<_>>());
            match expected {
                Some(planes) => assert_eq!(got, Ok(planes.iter().map(|plane| plane.to_vec()).collect()), "{form:?} {ids:?}"),
                None => assert_eq!(got, Err(RuntimeFailure::InferenceFailed), "{form:?} {ids:?}"),
            }
        }
    }
}
