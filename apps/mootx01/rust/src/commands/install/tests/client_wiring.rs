// codechi:test rit
use super::super::*;
use crate::test_support::ScratchDir;

/// The single "codex" entry wires ~/.codex/config.toml once and is idempotent —
/// a second install on an already-wired config replaces the block in place
/// rather than appending a duplicate.
#[test]
fn codex_install_is_idempotent() {
    let home = ScratchDir::new("mootx01-codex-idem");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let codex = reg.iter().find(|c| c.id == "codex").unwrap().clone();

    install_one(&codex, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .expect("first install must succeed");
    install_one(&codex, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .expect("second install must be idempotent");

    let config_path = codex.config_path(&home).unwrap();
    let text = std::fs::read_to_string(&config_path).unwrap();
    let count = text
        .lines()
        .filter(|l| l.trim() == "[mcp_servers.mootx01]")
        .count();
    assert_eq!(
        count, 1,
        "idempotent install must leave exactly one [mcp_servers.mootx01] table; got {count}"
    );
}

#[test]
fn codex_no_daemon_install_writes_direct_stdio_without_url() {
    let home = ScratchDir::new("mootx01-codex-stdio");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let codex = reg.iter().find(|c| c.id == "codex").unwrap().clone();
    install_one_with_transport(
        &codex,
        &home,
        "/usr/local/bin/mootx01",
        "http://127.0.0.1:4242",
        Location::Global,
        true,
        true,
    )
    .expect("direct stdio install must succeed");

    let config_path = codex.config_path(&home).unwrap();
    let text = std::fs::read_to_string(&config_path).unwrap();
    assert!(text.contains("command = \"/usr/local/bin/mootx01\""));
    assert!(text.contains("args = [\"serve\"]"));
    assert!(text.contains(
        "env = { MOOTX01_HTTP_PORT = \"\", MOOTX01_VAULT = \"0\" }"
    ));
    assert!(!text.contains("url = "));
}
