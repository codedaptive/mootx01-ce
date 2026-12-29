// codechi:test zut
use super::bearer_token;
use std::collections::BTreeMap;

fn token(authorization: Option<&str>) -> Option<String> {
    let headers: BTreeMap<String, String> =
        authorization.map(|value| ("authorization".to_owned(), value.to_owned())).into_iter().collect();
    bearer_token(&headers).map(str::to_owned)
}

#[test]
fn bearer_prefix_in_any_case_gives_the_trimmed_token() {
    assert_eq!(token(Some("Bearer abc123")).as_deref(), Some("abc123"));
    assert_eq!(token(Some("bEaReR abc123")).as_deref(), Some("abc123"));
    assert_eq!(token(Some("Bearer  \tabc123\u{a0}")).as_deref(), Some("abc123"));
}

#[test]
fn bare_prefix_gives_an_empty_token() {
    assert_eq!(token(Some("Bearer ")).as_deref(), Some(""));
}

#[test]
fn other_schemes_and_absent_header_give_none() {
    for value in ["Basic abc123", "Bearer", "Bearerabc123", "", "é"] {
        assert_eq!(token(Some(value)), None, "{value:?}");
    }
    assert_eq!(token(None), None);
}
