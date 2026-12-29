// codechi:test zit
use super::*;
use crate::core::merge::write_continue_stdio_yaml;
use super::super::test_support::tmp;

#[test]
fn continue_yaml_shapes() {
    let dir = tmp("yaml");
    let p = dir.join("mootx01.yaml");
    write_continue_yaml(&p, "/b", Some("http://u")).unwrap();
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "type: streamable-http\nurl: http://u\n"
    );
    write_continue_yaml(&p, "/b", None).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "command: /b\nargs: []\n");
    write_continue_stdio_yaml(&p, "/b", true).unwrap();
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "command: /b\nargs: [\"serve\"]\nenv:\n  MOOTX01_HTTP_PORT: \"\"\n  MOOTX01_VAULT: \"0\"\n"
    );
}
