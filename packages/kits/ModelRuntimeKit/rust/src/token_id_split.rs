use crate::RuntimeFailure;

/// A host-side split of token ids into small integer digits for models whose
/// engine refuses int32 inputs (the Neural Engine does). Such a model takes
/// its ids as float16 planes instead, and float16 holds every integer up to
/// 2048 exactly, so each digit stays at or below 2047. The model rebuilds the
/// id from the digits inside its graph. Swift twin: `TokenIDSplit`.
///
/// Every digit is a non-negative integer no greater than 2047; a caller makes
/// one float16 from each with no rounding. The digits are integers, not
/// float16 values, so this crate needs no float16 type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenIdSplit {
    /// Two planes `[hi, lo]`, `id = hi * 256 + lo`. Accepts `0..=524_287`
    /// (hi at most 2047, lo at most 255). The Core AI exports take this form.
    HiLo,
    /// Three planes `[high, mid, low]`, `id = (high * 64 + mid) * 64 + low`.
    /// Accepts `0..=8_388_607` (high at most 2047, mid and low at most 63).
    /// The ONNX exports take this form.
    Base64,
}

impl TokenIdSplit {
    /// The largest id the form can represent with its top digit at most 2047.
    fn maximum_id(self) -> i64 {
        match self {
            Self::HiLo => 524_287,
            Self::Base64 => 8_388_607,
        }
    }

    /// The place value of each plane, most significant first: the top digit
    /// is `id / divisors[0]`, and each later digit is what remains divided by
    /// the next place value.
    fn divisors(self) -> &'static [i64] {
        match self {
            Self::HiLo => &[256, 1],
            Self::Base64 => &[4_096, 64, 1],
        }
    }

    /// The digit planes of `ids`, most significant first; each plane holds
    /// `ids.len()` digits in id order. Returns `InferenceFailed` when any id is
    /// below 0 or above the form's bound, before any digit is made, so one bad
    /// id refuses the whole call.
    pub fn digits(self, ids: &[i64]) -> Result<Vec<Vec<u16>>, RuntimeFailure> {
        // The range check comes first: every later u16 conversion is then of a
        // value in 0..=2047, so `as u16` cannot wrap.
        if !ids.iter().all(|id| (0..=self.maximum_id()).contains(id)) {
            return Err(RuntimeFailure::InferenceFailed);
        }
        let divisors = self.divisors();
        let mut planes = vec![Vec::with_capacity(ids.len()); divisors.len()];
        for &id in ids {
            let mut rest = id;
            for (plane, &divisor) in planes.iter_mut().zip(divisors) {
                plane.push((rest / divisor) as u16);
                rest %= divisor;
            }
        }
        Ok(planes)
    }
}
