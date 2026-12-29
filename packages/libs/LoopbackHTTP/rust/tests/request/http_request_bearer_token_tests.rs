// codechi:test zit
use std::collections::HashMap;

use loopback_http::HTTPRequest;

#[test]
fn bearer_token() {
    let rows: [(&str, &str, Option<&str>); 10] = [
        ("VBT-1", "Bearer abc", Some("abc")),
        ("VBT-2", "BEARER abc", Some("abc")),
        ("VBT-3", "bEaReR \tabc \t", Some("abc")),
        ("VBT-4", "bearer \u{0301}abc", Some("\u{0301}abc")),
        ("VBT-5", "Bearer\u{0301} abc", None),
        ("VBT-6", "Bearerabc", None),
        ("VBT-7", "Bearer", None),
        ("VBT-8", "Basic abc", None),
        ("VBT-10", "Bearer \t\u{00A0}tok\u{3000} ", Some("\u{00A0}tok\u{3000}")),
        ("VBT-11", "Bearer \u{00A0}", Some("\u{00A0}")),
    ];
    for (id, raw, expected) in rows {
        let headers = HashMap::from([("authorization".to_string(), raw.to_string())]);
        let request = HTTPRequest::new(
            "GET".to_string(),
            "/".to_string(),
            String::new(),
            headers,
            Vec::new(),
            0,
        );
        assert_eq!(request.bearer_token().as_deref(), expected, "{id}");
    }
}
