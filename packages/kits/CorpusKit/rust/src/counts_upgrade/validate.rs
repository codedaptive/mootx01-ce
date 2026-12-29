// validate.rs: `validate`, the frozen codec-one frame validator, with its bounded reader and stock seeds.

use super::{CorpusCountsUpgradeReason, LSA, RI};
use std::collections::HashSet;

// Frozen stock projection seeds are ownership evidence, not runtime defaults.
const RI_SEED: u64 = 0x5249_5F56_315F_4D58;
const LSA_SEED: u64 = 0x4C53_415F_5631_5F4D;

// Every length is checked against the remaining input before slicing, looping
// or allocating. No mutable runtime codec or provider import can broaden ownership.
struct FrozenReader<'a> {
    remaining: &'a [u8],
}
impl<'a> FrozenReader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.remaining.len() {
            return None;
        }
        let (head, tail) = self.remaining.split_at(n);
        self.remaining = tail;
        Some(head)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn string(&mut self) -> Option<&'a str> {
        let n = usize::try_from(self.u32()?).ok()?;
        std::str::from_utf8(self.take(n)?).ok()
    }
}

pub(super) fn validate(bytes: &[u8], model: &str, version: &str) -> Result<(), CorpusCountsUpgradeReason> {
    use CorpusCountsUpgradeReason as R;
    let mut reader = FrozenReader { remaining: bytes };
    let embedded_model = reader.string().ok_or(R::MalformedFrame)?;
    let embedded_version = reader.string().ok_or(R::MalformedFrame)?;
    if embedded_model != model || embedded_version != version {
        return Err(R::IdentityMismatch);
    }
    let seed = reader.u64().ok_or(R::MalformedFrame)?;
    if seed != if model == RI { RI_SEED } else { LSA_SEED } {
        return Err(R::SeedMismatch);
    }
    if model == LSA {
        reader.u32().ok_or(R::MalformedFrame)?;
    }
    let count =
        usize::try_from(reader.u32().ok_or(R::MalformedFrame)?).map_err(|_| R::MalformedFrame)?;
    // At least a string-length and vector-length/index word per entry.
    if count > reader.remaining.len() / 8 {
        return Err(R::MalformedFrame);
    }
    let mut previous: Option<&str> = None;
    let mut indices = HashSet::new();
    for _ in 0..count {
        let term = reader.string().ok_or(R::MalformedFrame)?;
        if previous.is_some_and(|p| p.as_bytes() >= term.as_bytes()) {
            return Err(R::MalformedFrame);
        }
        previous = Some(term);
        let value = reader.u32().ok_or(R::MalformedFrame)?;
        if model == RI {
            // The historical stock writer's context vectors are exactly 2048 f32s.
            if value != 2048 {
                return Err(R::MalformedFrame);
            }
            let vector = reader.take(2048 * 4).ok_or(R::MalformedFrame)?;
            for component in vector.chunks_exact(4) {
                let bits = u32::from_le_bytes(component.try_into().map_err(|_| R::MalformedFrame)?);
                if !f32::from_bits(bits).is_finite() {
                    return Err(R::MalformedFrame);
                }
            }
        } else {
            let index = usize::try_from(value).map_err(|_| R::MalformedFrame)?;
            // A vocabulary index map is a bijection onto 0..<count, not a df map.
            if index >= count || !indices.insert(index) {
                return Err(R::MalformedFrame);
            }
        }
    }
    if !reader.remaining.is_empty() {
        return Err(R::MalformedFrame);
    }
    Ok(())
}
