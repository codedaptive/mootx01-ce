use harness::SplitMix64;
use substrate_types::fingerprint256::Fingerprint256;

pub(crate) fn fingerprint_from_rng(rng: &mut SplitMix64) -> Fingerprint256 {
    Fingerprint256 {
        block0: rng.next(),
        block1: rng.next(),
        block2: rng.next(),
        block3: rng.next(),
    }
}
