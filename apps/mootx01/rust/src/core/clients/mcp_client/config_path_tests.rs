// codechi:test rit
use crate::core::clients::{supported, ConfigFormat};
use crate::core::clients::test_support::tmp_home;

#[test]
fn codex_config_path_resolves_to_dotcodex() {
    // The single "codex" entry must resolve to ~/.codex/config.toml using
    // join_rel so Windows paths use native backslash separators.
    let home = tmp_home("codex-path");
    let cx = supported().into_iter().find(|c| c.id == "codex").unwrap();
    let resolved = cx.config_path(&home).expect("codex must have a config path");
    assert!(
        resolved.ends_with(std::path::Path::new(".codex/config.toml"))
            || resolved.ends_with(std::path::Path::new(".codex\\config.toml")),
        "codex config path must end with .codex/config.toml; got: {resolved:?}"
    );
}

#[test]
fn grok_config_path_resolves_to_dotgrok() {
    let home = tmp_home("grok-path");
    let gk = supported().into_iter().find(|c| c.id == "grok").unwrap();
    let resolved = gk.config_path(&home).expect("grok must have a config path");
    assert!(
        resolved.ends_with(std::path::Path::new(".grok/config.toml"))
            || resolved.ends_with(std::path::Path::new(".grok\\config.toml")),
        "grok config path must end with .grok/config.toml; got: {resolved:?}"
    );
    assert_eq!(gk.display_name, "Grok CLI");
    assert!(gk.supports_local_http);
    assert!(!gk.http_entry_includes_type);
    assert_eq!(gk.format, ConfigFormat::Toml);
}
