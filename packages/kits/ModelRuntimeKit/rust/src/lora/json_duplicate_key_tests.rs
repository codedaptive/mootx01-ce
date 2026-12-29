// codechi:test zut
use super::json_duplicate_key;

#[test]
fn first_duplicate_is_local_to_one_object_and_decoded() {
    for (json, expected) in [
        (r#"{"a":"{\"b\":1}","b":2}"#, None),
        (r#"{"a":1,"b":[{"a":2},{"a":3}]}"#, None),
        (r#"{"a":1,"b":[{"x":0,"x":1}],"a":2}"#, Some("x")),
        (r#"{"a":0,"a":{"x":0,"x":1}}"#, Some("a")),
        (r#"{"\u0061":[],"a":true}"#, Some("a")),
        (r#"{"\ud834\udd1e":null,"𝄞":0}"#, Some("𝄞")),
        (r#"{"a\"b":1,"a\u0022b":2}"#, Some("a\"b")),
        (r#"["\"a\":{",{"\\":1,"\u005c":2}]"#, Some("\\")),
        (r#"{"":0,"":1}"#, Some("")),
        (r#"{"a":1,"a":2}x"#, None),
        (r#"{"a":1,"a":2,"x":"\ud800"}"#, None),
    ] {
        assert_eq!(json_duplicate_key(json.as_bytes()).as_deref(), expected, "{json}");
    }
}
