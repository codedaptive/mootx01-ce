// codechi:test rit
use super::*;
use crate::core::merge::merge_into_toml_config;
use super::super::test_support::{client, tmp, CRLF_CODEX_CONFIG};

#[test]
fn toml_remove_round_trip() {
    let dir = tmp("toml-rm");
    let p = dir.join("config.toml");
    std::fs::write(&p, "model = \"o3\"\n").unwrap();
    merge_into_toml_config(&p, &client("codex"), "mootx01", "/b", "http://u").unwrap();
    assert!(std::fs::read_to_string(&p).unwrap().contains("[mcp_servers.mootx01]"));
    assert!(remove_from_toml_config(&p, "mootx01").unwrap());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "model = \"o3\"\n");
    assert!(!remove_from_toml_config(&p, "mootx01").unwrap());
}

/// Remove on the same CRLF input. The mootx01 table and its body are
/// dropped, the foreign CRLF lines are kept byte for byte, and the file ends
/// with one CRLF newline.
#[test]
fn toml_remove_strips_crlf_table() {
    let dir = tmp("toml-crlf-rm");
    let p = dir.join("config.toml");
    std::fs::write(&p, CRLF_CODEX_CONFIG).unwrap();
    assert!(remove_from_toml_config(&p, "mootx01").unwrap());
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n"
    );
}
