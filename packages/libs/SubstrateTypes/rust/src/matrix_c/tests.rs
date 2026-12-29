// codechi:test zit
use super::*;

#[test]
fn zero_rows_gives_zero_matrix() {
    let mut f = MatrixF::new();
    f.set(3, 2, 100);
    f.set(10, 5, 999);
    let c = MatrixC::derive(&f, 0);
    for v in c.cells() {
        assert_eq!(*v, 0.0);
    }
}

#[test]
fn derive_marginal_half() {
    let mut f = MatrixF::new();
    f.set(0, 0, 50);
    let c = MatrixC::derive(&f, 100);
    assert!((c.get(0, 0) - 0.5).abs() < 1e-7);
}

#[test]
fn derive_marginal_one_third() {
    // 1/3 has a non-terminating binary expansion; pin its f32 bit
    // pattern (0x3eaaaaab).
    let mut f = MatrixF::new();
    f.set(0, 0, 1);
    let c = MatrixC::derive(&f, 3);
    assert_eq!(c.get(0, 0).to_bits(), 0x3eaa_aaabu32);
}

#[test]
fn wire_length_mismatch() {
    for length in [0, 863, 865] {
        assert_eq!(MatrixC::read_wire(&vec![0; length]).unwrap_err(), MatrixWireError::LengthMismatch);
    }
}

#[test]
fn wire_float_bits() {
    let patterns = [0x7FC01234u32, 0x7F800000, 0xFF800000, 0x80000000];
    let mut bytes = vec![0; MatrixC::WIRE_BYTES];
    for (index, pattern) in patterns.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&pattern.to_le_bytes());
    }
    let matrix = MatrixC::read_wire(&bytes).unwrap();
    let mut encoded = Vec::new();
    matrix.write_wire(&mut encoded);
    assert_eq!(encoded, bytes);
}

#[test]
fn wire_round_trip() {
    let mut c = MatrixC::new();
    c.set(0, 0, 0.5);
    c.set(35, 5, 0.123_456);
    c.set(17, 3, -1.0); // exotic but possible
    let mut bytes = Vec::new();
    c.write_wire(&mut bytes);
    assert_eq!(bytes.len(), MatrixC::WIRE_BYTES);
    let back = MatrixC::read_wire(&bytes).unwrap();
    assert_eq!(back, c);
}
