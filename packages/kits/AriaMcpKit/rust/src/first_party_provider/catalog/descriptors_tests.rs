// codechi:test zut
use super::descriptors::descriptors;

#[test]
fn descriptors_are_in_generated_name_order() {
    let names: Vec<String> = descriptors().into_iter().map(|descriptor| descriptor.public_name).collect();
    assert_eq!(names.len(), 28);
    assert_eq!(names[0], "moot_confirm_memory");
    assert_eq!(names[1], "moot_connection_proposals");
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
}
