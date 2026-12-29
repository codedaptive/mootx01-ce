// codechi:test rit
use super::*;

fn plane(values: &[f32]) -> Vec<f16> {
    values.iter().copied().map(f16::from_f32).collect()
}

#[test]
fn member_planes_split_padded_ids_and_mask_the_padding() {
    let rows: [(&str, Vec<u32>, u32, usize, Result<Vec<Vec<f16>>, RuntimeFailure>); 3] = [
        ("4100 is 1*4096 + 0*64 + 4", vec![2, 4100, 3], 0, 5, Ok(vec![
            plane(&[0., 1., 0., 0., 0.]),
            plane(&[0., 0., 0., 0., 0.]),
            plane(&[2., 4., 3., 0., 0.]),
            plane(&[1., 1., 1., 0., 0.]),
        ])),
        ("pad 65 splits as 0 1 1", vec![7], 65, 3, Ok(vec![
            plane(&[0., 0., 0.]),
            plane(&[0., 1., 1.]),
            plane(&[7., 1., 1.]),
            plane(&[1., 0., 0.]),
        ])),
        ("id past the split range", vec![8_388_608], 0, 2, Err(RuntimeFailure::InferenceFailed)),
    ];
    for (case, ids, pad, length, expected) in rows {
        assert_eq!(member_planes(&ids, pad, length), expected, "{case}");
    }
}
