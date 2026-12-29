// codechi:test zit
use super::*;
use crate::core::depth::InstallBundle;
use crate::core::depth::test_support::{codex_test_home, join_rel};

#[test]
fn hosts_sharing_the_agents_root_get_their_own_plugin_directory() {
    let home = codex_test_home();
    let bundle = InstallBundle::embedded();
    let codex = plugin_install_directory(bundle.host("codex").unwrap(), &home);
    let copilot = plugin_install_directory(bundle.host("github-copilot").unwrap(), &home);
    let claude = plugin_install_directory(bundle.host("claude-code").unwrap(), &home);
    assert_ne!(codex, copilot, "two hosts on ~/.agents must not share one package directory");
    assert_eq!(codex.file_name().unwrap(), "mootx01-plugin-codex");
    assert_eq!(copilot.file_name().unwrap(), "mootx01-plugin-github-copilot");
    assert_eq!(claude, join_rel(&home, ".claude/mootx01-plugin"), "a host with its own root keeps the plain name");
}
