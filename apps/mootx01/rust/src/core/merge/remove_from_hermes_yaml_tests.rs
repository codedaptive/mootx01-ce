// codechi:test rit
use super::*;
use crate::core::merge::merge_into_hermes_yaml;
use super::super::test_support::tmp;

#[test]
fn hermes_remove_round_trip() {
    let dir = tmp("hermes-rm");
    let p = dir.join("config.yaml");
    let original = "model:\n  default: \"x\"\nmcp_servers:\n  time:\n    command: uvx\n";
    std::fs::write(&p, original).unwrap();
    merge_into_hermes_yaml(&p, "mootx01", "http://u").unwrap();
    assert!(std::fs::read_to_string(&p).unwrap().contains("  mootx01:"));
    assert!(remove_from_hermes_yaml(&p, "mootx01").unwrap());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), original);
    assert!(!remove_from_hermes_yaml(&p, "mootx01").unwrap());
}

#[test]
fn hermes_remove_drops_section_we_created_byte_identical() {
    // No mcp_servers section in the original (only a commented one, as
    // hermes' seeded example file has): install creates it, uninstall
    // must remove it again — byte-identical restore.
    let dir = tmp("hermes-rm-section");
    let p = dir.join("config.yaml");
    let original = "model:\n  default: \"x\"\n\n# mcp_servers:\n#   time:\n#     command: uvx\n";
    std::fs::write(&p, original).unwrap();
    merge_into_hermes_yaml(&p, "mootx01", "http://u").unwrap();
    assert!(std::fs::read_to_string(&p).unwrap().ends_with("\nmcp_servers:\n  mootx01:\n    url: http://u\n"));
    assert!(remove_from_hermes_yaml(&p, "mootx01").unwrap());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), original);
    // A section that retains real content is never dropped (covered by
    // hermes_remove_round_trip above).
}
