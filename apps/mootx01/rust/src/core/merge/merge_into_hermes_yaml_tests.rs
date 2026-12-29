// codechi:test zit
use super::*;
use super::super::test_support::tmp;

// --- Hermes shared YAML ---

#[test]
fn hermes_merge_creates_section_at_eof_when_absent() {
    let dir = tmp("hermes-new");
    let p = dir.join("config.yaml");
    std::fs::write(&p, "model:\n  default: \"x\"\n").unwrap();
    merge_into_hermes_yaml(&p, "mootx01", "http://127.0.0.1:4242").unwrap();
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "model:\n  default: \"x\"\n\nmcp_servers:\n  mootx01:\n    url: http://127.0.0.1:4242\n"
    );
}

#[test]
fn hermes_merge_preserves_other_servers_and_replaces_ours() {
    let dir = tmp("hermes-merge");
    let p = dir.join("config.yaml");
    std::fs::write(
        &p,
        "# comment\nmcp_servers:\n  time:\n    command: uvx\n    args: [\"mcp-server-time\"]\n  mootx01:\n    url: http://stale:1\n\ntts:\n  engine: edge\n",
    )
    .unwrap();
    merge_into_hermes_yaml(&p, "mootx01", "http://127.0.0.1:4242").unwrap();
    let got = std::fs::read_to_string(&p).unwrap();
    assert_eq!(
        got,
        "# comment\nmcp_servers:\n  mootx01:\n    url: http://127.0.0.1:4242\n  time:\n    command: uvx\n    args: [\"mcp-server-time\"]\n\ntts:\n  engine: edge\n"
    );
}

#[test]
fn hermes_merge_refuses_flow_style() {
    let dir = tmp("hermes-flow");
    let p = dir.join("config.yaml");
    std::fs::write(&p, "mcp_servers: {}\n").unwrap();
    let err = merge_into_hermes_yaml(&p, "mootx01", "http://u").unwrap_err();
    assert!(matches!(err, MergeError::MalformedConfig { .. }));
}

#[test]
fn hermes_does_not_touch_same_key_under_other_sections() {
    // A `  mootx01:` line under a DIFFERENT top-level key must survive.
    let dir = tmp("hermes-scope");
    let p = dir.join("config.yaml");
    std::fs::write(
        &p,
        "aliases:\n  mootx01:\n    note: unrelated\nmcp_servers:\n  mootx01:\n    url: http://stale:1\n",
    )
    .unwrap();
    merge_into_hermes_yaml(&p, "mootx01", "http://new:2").unwrap();
    let got = std::fs::read_to_string(&p).unwrap();
    assert!(got.contains("aliases:\n  mootx01:\n    note: unrelated"));
    assert!(got.contains("mcp_servers:\n  mootx01:\n    url: http://new:2"));
    assert!(!got.contains("stale"));
}
