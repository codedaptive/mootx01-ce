// codechi:test rit
use super::super::*;
use std::path::PathBuf;
use crate::cli::Location;
use crate::core::clients;
use crate::test_support::ScratchDir;

#[test]
fn claude_code_location_paths_cover_local_project_files() {
    let home = ScratchDir::new("mootx01-claude-paths");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let claude = reg.iter().find(|c| c.id == "claude-code").unwrap().clone();

    assert_eq!(
        config_paths(&claude, &home, Some(Location::Local)),
        vec![PathBuf::from(".mcp.json")]
    );
    assert_eq!(
        claude_settings_paths(&home, Some(Location::Local)),
        vec![PathBuf::from(".claude").join("settings.json")]
    );

    let both = config_paths(&claude, &home, None);
    assert!(both.contains(&home.join(".claude.json")));
    assert!(both.contains(&PathBuf::from(".mcp.json")));
}
