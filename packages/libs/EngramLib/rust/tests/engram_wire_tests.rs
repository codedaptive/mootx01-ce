// codechi:test rit
//! Proves the wire, block and zero surface of `Engram` is reachable through
//! `engram_lib` alone: these tests import nothing from `substrate_types`.
//! Twins of the Swift suite's wire tests, paired by name.

use engram_lib::{Engram, WireError};

/// The pinned engram: four distinct blocks so a block swap or a byte-order
/// error changes the wire bytes.
fn pinned() -> Engram {
    Engram::new(
        0x0123456789ABCDEF,
        0xFEDCBA9876543210,
        0x0F0F0F0F0F0F0F0F,
        0xAAAAAAAAAAAAAAAA,
    )
}

/// Wire form of `pinned()`: block 0 first, each block little-endian.
const PINNED_WIRE: [u8; 32] = [
    0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0x01, //
    0x10, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE, //
    0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, //
    0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
];

#[test]
fn wire_round_trip() {
    let e = pinned();
    assert_eq!(e.wire_bytes(), PINNED_WIRE);
    assert_eq!(Engram::from_wire_bytes(&PINNED_WIRE), Ok(e));
}

#[test]
fn wire_wrong_length() {
    for n in [31usize, 33] {
        assert_eq!(
            Engram::from_wire_bytes(&vec![0u8; n]),
            Err(WireError::InvalidWireLength(n)),
            "length {n}"
        );
    }
}

#[test]
fn wire_blocks() {
    let e = pinned();
    assert_eq!(e.block0, 0x0123456789ABCDEF);
    assert_eq!(e.block1, 0xFEDCBA9876543210);
    assert_eq!(e.block2, 0x0F0F0F0F0F0F0F0F);
    assert_eq!(e.block3, 0xAAAAAAAAAAAAAAAA);
}

#[test]
fn wire_zero() {
    let z = Engram::ZERO;
    assert_eq!(z.wire_bytes(), [0u8; 32]);
    assert_eq!([z.block0, z.block1, z.block2, z.block3], [0u64; 4]);
}
