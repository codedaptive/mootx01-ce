// codechi:test zit
use super::sample;

#[test]
fn trust_accessor_reads_bits_18_23() {
    use crate::adjectives::Trust;
    let mut d = sample();
    // Default is the neutral baseline.
    assert_eq!(d.trust(), Trust::Verbatim);
    // Canonical (raw 3) at bits 18-23.
    d.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    assert_eq!(d.trust(), Trust::Canonical);
    // Lower-field bits (sensitivity at 6-11) don't leak into trust.
    d.adjective_bitmap |= crate::adjectives::AdjectiveSensitivity::Secret.raw_value() << 6;
    assert_eq!(d.trust(), Trust::Canonical);
    // Ambient (raw 6) — the highest used case.
    d.adjective_bitmap = Trust::Ambient.raw_value() << 18;
    assert_eq!(d.trust(), Trust::Ambient);
}
