// codechi:test rit
use super::*;
use super::super::test_support::tmp;

#[test]
fn toml_direct_stdio_writes_serve_and_vault_off_without_url() {
    let dir = tmp("toml-stdio");
    let p = dir.join("config.toml");
    merge_into_toml_stdio_config(&p, "mootx01", "/b", true).unwrap();
    let text = std::fs::read_to_string(&p).unwrap();
    assert!(text.contains("command = \"/b\""));
    assert!(text.contains("args = [\"serve\"]"));
    assert!(text.contains(
        "env = { MOOTX01_HTTP_PORT = \"\", MOOTX01_VAULT = \"0\" }"
    ));
    assert!(!text.contains("url = "));
}

#[test]
fn toml_escaping_cases_stdio() {
    let cases = [
        (r"C:\Users\bob\.mootx01\bin\mootx01.exe", r#"command = "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        (r#"/home/o"x/bin/mootx01"#, r#"command = "/home/o\"x/bin/mootx01""#),
    ];
    let mut actual = Vec::new();
    for (binary, _) in cases {
        let dir = tmp("toml-stdio-escape");
        let path = dir.join("config.toml");
        merge_into_toml_stdio_config(&path, "mootx01", binary, true).unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        actual.push(text.lines().find(|line| line.starts_with("command = ")).unwrap().to_string());
    }
    assert_eq!(actual, cases.map(|(_, expected)| expected));
}
