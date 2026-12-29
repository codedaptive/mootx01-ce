// codechi:test zut
use super::is_provider_tool::is_provider_tool;

#[test]
fn provider_membership_excludes_public_only_tools() {
    assert!(is_provider_tool("moot_file_memory"));
    assert!(!is_provider_tool("moot_dream"));
}
