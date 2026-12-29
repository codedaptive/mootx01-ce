// codechi:test rit
use super::*;
use crate::core::permissions::test_support::tmp;

#[test]
fn grant_is_additive_and_idempotent() {
    let dir = tmp("grant");
    let p = dir.join("settings.json");
    std::fs::write(&p, br#"{"permissions":{"allow":["Bash(ls:*)"]},"theme":"dark"}"#).unwrap();
    let added = grant(&p).unwrap();
    assert!(added >= 50);
    assert_eq!(grant(&p).unwrap(), 0); // idempotent
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(v["theme"], "dark");
    let allow = v["permissions"]["allow"].as_array().unwrap();
    assert_eq!(allow[0], "Bash(ls:*)"); // preserved, in place
}

#[test]
fn grant_tolerates_leading_utf8_bom() {
    // Regression: Windows PowerShell 5.1's `Set-Content -Encoding UTF8`
    // writes a UTF-8 BOM. serde_json rejected the resulting settings.json
    // as "not valid JSON", so `mootx01 install` refused to merge the
    // Claude Code permission allow-list. read_settings now strips the BOM.
    let dir = tmp("bom");
    let p = dir.join("settings.json");
    let mut bytes = vec![0xEF, 0xBB, 0xBF]; // UTF-8 BOM
    bytes.extend_from_slice(br#"{"permissions":{"allow":["Bash(ls:*)"]},"theme":"dark"}"#);
    std::fs::write(&p, &bytes).unwrap();

    let added = grant(&p).unwrap();
    assert!(added >= 50, "BOM'd settings must still merge, got {added}");
    // The rewrite drops the BOM, and the foreign data survives.
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(v["theme"], "dark");
    assert_eq!(v["permissions"]["allow"][0], "Bash(ls:*)");
}
