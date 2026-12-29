// codechi:test zut
use super::*;

#[test]
fn decode_mask_opens_the_filled_slots_before_the_step() {
    let rows: [(&str, usize, usize, Vec<i32>); 4] = [
        ("first slot", 0, 4, vec![0, 0, 0, 0]),
        ("middle slot", 2, 5, vec![1, 1, 0, 0, 0]),
        ("last slot", 3, 4, vec![1, 1, 1, 0]),
        ("width is MAX", 1, 2, vec![1, 0]),
    ];
    for (name, position, maximum, expected) in rows {
        assert_eq!(decode_mask(position, maximum), expected, "{name}");
    }
}
