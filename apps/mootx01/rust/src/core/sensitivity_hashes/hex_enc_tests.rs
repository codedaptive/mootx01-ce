// codechi:test zit
use super::*;
use crate::core::sensitivity_hashes::hex_dec;

/// hex_enc → hex_dec round-trip.
#[test]
fn hex_roundtrip() {
    let bytes = [0x00u8, 0xffu8, 0x7eu8, 0x80u8, 0xabu8, 0xcd_u8];
    let enc = hex_enc(&bytes);
    let dec = hex_dec(&enc).expect("hex_dec");
    assert_eq!(dec, bytes);
}
