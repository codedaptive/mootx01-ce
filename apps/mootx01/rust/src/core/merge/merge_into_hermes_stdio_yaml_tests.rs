// codechi:test zit
use super::*;
use super::super::test_support::tmp;

#[test]
fn hermes_direct_stdio_replaces_url_with_serve_command() {
    let dir = tmp("hermes-stdio");
    let p = dir.join("config.yaml");
    std::fs::write(
        &p,
        "mcp_servers:\n  mootx01:\n    url: http://127.0.0.1:4242\n",
    )
    .unwrap();
    merge_into_hermes_stdio_yaml(&p, "mootx01", "/b", true).unwrap();
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "mcp_servers:\n  mootx01:\n    command: /b\n    args: [\"serve\"]\n    env:\n      MOOTX01_HTTP_PORT: \"\"\n      MOOTX01_VAULT: \"0\"\n"
    );
}
