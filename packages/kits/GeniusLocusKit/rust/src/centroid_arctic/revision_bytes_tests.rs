// codechi:test zut
// centroid_arctic/revision_bytes_tests.rs — the coefficient identity bytes against their string formula.
use super::coefficient_identity_bytes;

/// The coefficient identity bytes are the decimal bit patterns joined by commas: the text
/// every stored revision was taken over.
#[test]
fn identity_bytes_match_the_string_formula() {
    let rows: Vec<Vec<f32>> = vec![
        vec![0.0, -0.0, 1.0, -1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::from_bits(1), f32::MAX, 0.1],
        vec![], vec![3.25], vec![f32::from_bits(u32::MAX), f32::from_bits(10), f32::from_bits(9)],
    ];
    for sample in [rows, vec![], vec![vec![]], vec![vec![0.0]]] {
        let expected = sample.iter().flat_map(|r| r.iter().map(|v| v.to_bits().to_string())).collect::<Vec<_>>().join(",");
        assert_eq!(coefficient_identity_bytes(sample.iter().map(Vec::as_slice)), expected.into_bytes());
    }
}
