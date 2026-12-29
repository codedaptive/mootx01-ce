// codechi:test zut
use super::tool_names::tool_names;

#[test]
fn tool_names_are_the_provider_set() {
    let names = tool_names();
    assert_eq!(names.len(), 28);
    assert!(names.contains("moot_file_memory"));
    assert!(names.contains("moot_review_fact"));
    assert!(!names.contains("moot_dream"));
}
