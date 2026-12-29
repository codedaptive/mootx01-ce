// codechi:test rit
use super::super::*;
use super::support::*;
use crate::cli::Location;
use crate::core::clients;

const MOOT_ENTRY: &str = r#"{"mcpServers":{"mootx01":{"type":"http","url":"http://127.0.0.1:4242"}}}"#;

#[test]
fn wired_clients_returns_only_wired_not_detected() {
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let rows: [(&str, &str, Vec<&str>); 2] = [
        ("detected but not wired", "{}", vec![]),
        ("wired", MOOT_ENTRY, vec!["claude-code"]),
    ];
    for (name, claude_json, expected) in rows {
        let home = tmp_home(&format!("wired-clients-{}", name.replace(' ', "-")));
        let project = tmp_home(&format!("wired-clients-project-{}", name.replace(' ', "-")));
        std::fs::write(home.join(".claude.json"), claude_json).unwrap();
        std::fs::create_dir(home.join(".continue")).unwrap();
        let wired = wired_clients(&registry, &home, &project, Some(Location::Global));
        assert_eq!(wired.iter().map(|c| c.id).collect::<Vec<_>>(), expected, "{name}");
    }
}

#[test]
fn wired_clients_counts_the_project_mcp_json_only_for_local() {
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let rows: [(&str, Option<Location>, Vec<&str>); 3] = [
        ("default", None, vec![]),
        ("global", Some(Location::Global), vec![]),
        ("local", Some(Location::Local), vec!["claude-code"]),
    ];
    for (name, location, expected) in rows {
        let home = tmp_home(&format!("wired-clients-location-{name}"));
        let project = tmp_home(&format!("wired-clients-location-project-{name}"));
        std::fs::write(home.join(".claude.json"), "{}").unwrap();
        std::fs::write(project.join(".mcp.json"), MOOT_ENTRY).unwrap();
        let wired = wired_clients(&registry, &home, &project, location);
        assert_eq!(wired.iter().map(|c| c.id).collect::<Vec<_>>(), expected, "{name}");
    }
}
