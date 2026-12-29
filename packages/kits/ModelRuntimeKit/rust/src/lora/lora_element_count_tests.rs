// codechi:test zut
use super::lora_element_count;

#[test]
fn element_count_is_the_checked_product() {
    for (shape, result) in [
        (vec![], Some(1)), (vec![2, 3, 4], Some(24)), (vec![0, 5], Some(0)), (vec![usize::MAX, 2], None),
        (vec![1usize << 62, 2], None),
    ] {
        assert_eq!(lora_element_count(&shape), result, "{shape:?}");
    }
}
