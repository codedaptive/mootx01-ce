// codechi:test zit
use super::*;

fn always_set(_f: usize, _b: usize) -> bool {
    true
}

fn never_set(_f: usize, _b: usize) -> bool {
    false
}

#[test]
fn fresh_matrix_zero() {
    let m = MatrixF::new();
    assert_eq!(m.total_count(), 0);
    assert_eq!(m.cells().len(), MatrixF::CELL_COUNT);
}

#[test]
fn apply_row_all_set_capture() {
    let mut m = MatrixF::new();
    m.apply_row(1, always_set);
    assert_eq!(m.total_count(), MatrixF::CELL_COUNT as i64);
    for c in m.cells() {
        assert_eq!(*c, 1);
    }
}

#[test]
fn apply_row_inverse() {
    let mut m = MatrixF::new();
    let row_pattern = |f: usize, b: usize| (f + b) % 2 == 0;
    m.apply_row(1, row_pattern);
    m.apply_row(-1, row_pattern);
    assert_eq!(m.total_count(), 0);
}

#[test]
fn never_set_is_noop() {
    let mut m = MatrixF::new();
    m.apply_row(1, never_set);
    assert_eq!(m.total_count(), 0);
}

#[test]
fn wire_length_mismatch() {
    for length in [0, 1727, 1729] {
        assert_eq!(MatrixF::read_wire(&vec![0; length]).unwrap_err(), MatrixWireError::LengthMismatch);
    }
}

#[test]
fn wire_round_trip() {
    let mut m = MatrixF::new();
    m.set(0, 0, 42);
    m.set(35, 5, -7);
    m.set(17, 3, 1_000_000);
    let mut bytes = Vec::new();
    m.write_wire(&mut bytes);
    assert_eq!(bytes.len(), MatrixF::WIRE_BYTES);
    let back = MatrixF::read_wire(&bytes).unwrap();
    assert_eq!(back, m);
}
