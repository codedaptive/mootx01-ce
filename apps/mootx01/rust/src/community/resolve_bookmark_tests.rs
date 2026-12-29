// codechi:test zut
use super::*;
use std::path::PathBuf;

#[test]
fn non_utf8_non_bookmark_resolves_to_nothing() {
    assert_eq!(resolve_bookmark(b"bplist00\xff\xfe\x80\xc0\0\x01"), None);
}

#[test]
fn non_file_url_text_resolves_to_nothing() {
    for text in ["https://example.com/x", "bplist00-123"] {
        assert_eq!(resolve_bookmark(text.as_bytes()), None);
    }
}

#[test]
fn file_url_text_resolves_to_its_path() {
    assert_eq!(resolve_bookmark(b"file:///no/such/123"), Some(PathBuf::from("/no/such/123")));
}

#[test]
fn file_url_authority_and_percent_escapes() {
    assert_eq!(resolve_bookmark(b"FiLe://host/a%20b"), Some(PathBuf::from("/a b")));
    assert_eq!(resolve_bookmark(b"file:/a%20b"), Some(PathBuf::from("/a b")));
}

#[test]
fn invalid_url_text_is_refused() {
    for text in ["file:///a b", "file:///a%2", "file:///a%zz", "file:relative", "file:///a\nb"] {
        assert_eq!(resolve_bookmark(text.as_bytes()), None, "{text:?}");
    }
}

/// `URL.path` holds no query or fragment, and Apple's `NSURL.path` documents
/// "If the path has a trailing slash, it is stripped"; the root stays `/`.
#[test]
fn query_fragment_and_trailing_slash_are_not_part_of_the_path() {
    assert_eq!(resolve_bookmark(b"file:///a/b/?x=1#y"), Some(PathBuf::from("/a/b")));
    assert_eq!(resolve_bookmark(b"file:///"), Some(PathBuf::from("/")));
}
