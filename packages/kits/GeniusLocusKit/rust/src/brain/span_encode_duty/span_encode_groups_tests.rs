use super::span_encode_groups::span_encode_groups;

#[test]
fn span_encode_groups_packs_whole_drawers_up_to_the_cap() {
    let rows: [(&[usize], Vec<std::ops::Range<usize>>); 6] = [
        (&[], vec![]),
        (&[32, 32, 32, 32, 32], vec![0..2, 2..4, 4..5]),
        (&[10, 10, 10], vec![0..3]),
        (&[70, 10], vec![0..1, 1..2]),
        (&[10, 70], vec![0..1, 1..2]),
        (&[64, 1], vec![0..1, 1..2]),
    ];
    for (counts, expected) in rows {
        let mut start = 0;
        let ranges: Vec<std::ops::Range<usize>> = counts.iter().map(|count| {
            start += count;
            start - count..start
        }).collect();
        assert_eq!(span_encode_groups(&ranges, 64), expected, "{counts:?}");
    }
}
