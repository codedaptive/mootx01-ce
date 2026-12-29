// codechi:test zut
use super::descriptor::descriptor;

#[test]
fn descriptor_finds_only_catalog_names() {
    let capture = descriptor("moot_file_memory").unwrap();
    assert_eq!(capture.identity, "first_party_memory_capture");
    assert_eq!(capture.public_name, "moot_file_memory");
    assert!(descriptor("moot_dream").is_none());
}
