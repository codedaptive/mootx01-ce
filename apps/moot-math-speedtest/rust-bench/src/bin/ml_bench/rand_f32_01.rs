use harness::SplitMix64;

pub(crate) fn rand_f32_01(rng: &mut SplitMix64) -> f32 {
    (rng.next() >> 32) as u32 as f32 / u32::MAX as f32
}
