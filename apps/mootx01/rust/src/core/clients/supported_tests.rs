// codechi:test zut
use super::*;

#[test]
fn registry_has_twelve_clients() {
    // 12 clients: Codex CLI + Desktop remain one "codex" entry (shared
    // ~/.codex/config.toml); Grok CLI is a separate TOML client at ~/.grok.
    assert_eq!(supported().len(), 12);
}
