// codechi:test zut
use super::catalog_statics::{DESCRIPTORS, DIGEST};

#[test]
fn catalog_statics_pin_the_swift_contract() {
    assert_eq!(DESCRIPTORS.len(), 28);
    assert_eq!(DESCRIPTORS[0].public_name, "moot_confirm_memory");
    assert_eq!(DIGEST.as_str(), "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47");
}
