// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;

#[test]
fn writes_manifest_registry_and_enabled_flag_preserving_others() {
    // Hermetic: call install_into with an explicit temp dir. Do NOT go
    // through install() here — its Windows resolver reads %LOCALAPPDATA%,
    // and on a Windows machine with Claude Desktop installed the test would
    // write a bogus entry into the user's LIVE extension registry.
    let tmp = ScratchDir::new("moot-ext");
    let claude = tmp.join("Claude");
    std::fs::create_dir_all(&claude).unwrap();
    // A pre-existing extension MUST survive the merge.
    std::fs::write(
        claude.join("extensions-installations.json"),
        br#"{"extensions":{"other.ext":{"id":"other.ext"}}}"#,
    )
    .unwrap();

    install_into(&claude, "/opt/mootx01/bin/mootx01", "1.0.11").unwrap();

    // 1. manifest — real command path, name collapses with raw wiring.
    let mpath = claude
        .join("Claude Extensions")
        .join(EXTENSION_ID)
        .join("manifest.json");
    let m: Value = serde_json::from_slice(&std::fs::read(&mpath).unwrap()).unwrap();
    assert_eq!(m["name"], "mootx01");
    assert_eq!(m["display_name"], "mootx01");
    assert_eq!(m["server"]["mcp_config"]["command"], "/opt/mootx01/bin/mootx01");
    assert_eq!(m["server"]["mcp_config"]["args"][0], "proxy");

    // 2. registry — our entry (local/unsigned) AND the pre-existing one.
    let reg: Value =
        serde_json::from_slice(&std::fs::read(claude.join("extensions-installations.json")).unwrap())
            .unwrap();
    assert_eq!(reg["extensions"][EXTENSION_ID]["source"], "local");
    assert_eq!(reg["extensions"][EXTENSION_ID]["signatureInfo"]["status"], "unsigned");
    assert_eq!(reg["extensions"][EXTENSION_ID]["version"], "1.0.11");
    assert_eq!(reg["extensions"]["other.ext"]["id"], "other.ext");

    // 3. enabled flag (else Desktop installs it disabled).
    let flag: Value = serde_json::from_slice(
        &std::fs::read(
            claude
                .join("Claude Extensions Settings")
                .join(format!("{EXTENSION_ID}.json")),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(flag["isEnabled"], true);
}
