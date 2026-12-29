// codechi:test zut
use super::user_path_kind;

#[test]
fn user_path_kind_cases() {
    let refused = |kind: &str| {
        format!(
            r"HKCU\Environment\Path is a {kind} registry value, not String (REG_SZ) or ExpandString (REG_EXPAND_SZ); it was left unchanged. Make it a String or ExpandString value, then run mootx01 upgrade again."
        )
    };
    let cases: [(&str, &str, Result<&str, String>); 6] = [
        ("REG_SZ", "String", Ok("String")),
        ("REG_EXPAND_SZ", "ExpandString", Ok("ExpandString")),
        ("missing", "", Ok("ExpandString")),
        ("REG_MULTI_SZ", "MultiString", Err(refused("MultiString"))),
        ("REG_BINARY", "Binary", Err(refused("Binary"))),
        ("REG_DWORD", "DWord", Err(refused("DWord"))),
    ];
    for (name, existing_kind, expected) in cases {
        assert_eq!(user_path_kind(existing_kind), expected, "{name}");
    }
}
