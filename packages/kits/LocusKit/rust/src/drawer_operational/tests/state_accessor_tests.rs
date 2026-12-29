// codechi:test zit
use super::sample;

#[test]
fn state_accessor_reads_bits_0_5() {
    use crate::adjectives::State;
    let mut d = sample();
    // Default bitmap → Active (raw 0).
    assert_eq!(d.state(), State::Active);
    // Tombstoned (raw 33) at bits 0–5.
    d.adjective_bitmap = State::Tombstoned.raw_value();
    assert_eq!(d.state(), State::Tombstoned);
    // Pending (raw 1).
    d.adjective_bitmap = State::Pending.raw_value();
    assert_eq!(d.state(), State::Pending);
    // Upper fields (sensitivity at 6–11) must not bleed into state read.
    d.adjective_bitmap = State::Accepted.raw_value()
        | (crate::adjectives::AdjectiveSensitivity::Secret.raw_value() << 6);
    assert_eq!(d.state(), State::Accepted);
}

#[test]
fn state_accessor_unknown_raw_fails_closed_to_rejected() {
    // A reserved raw value (e.g., 4) in bits 0–5 decodes to Rejected.
    let mut d = sample();
    d.adjective_bitmap = 4i64; // raw 4 is reserved per cookbook §2.3
    assert_eq!(d.state(), crate::adjectives::State::Rejected);
}
