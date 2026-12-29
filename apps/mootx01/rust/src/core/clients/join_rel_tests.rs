// codechi:test rit
use super::*;

/// join_rel yields one path component per relative segment, so no
/// component embeds an unsplit '/' (native rendering on Windows too).
#[test]
fn join_rel_uses_native_components() {
    use std::path::Component;
    let base = PathBuf::from("/home/user");
    let joined = join_rel(&base, ".codex/config.toml");
    let components: Vec<_> = joined
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    // Each segment must appear as its own component — no component may
    // contain a '/' (which would indicate an un-split embedded slash).
    assert!(
        components.iter().all(|c| !c.contains('/')),
        "expected no embedded '/' in any path component; got: {components:?}"
    );
    assert_eq!(components, vec!["home", "user", ".codex", "config.toml"]);
}
