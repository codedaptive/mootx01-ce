// codechi:test zit
use super::bookmark_path_error::BookmarkPathError;
use super::file_url_for_path::file_url_for_path;
use super::path_style::PathStyle;

#[test]
fn posix_paths_become_file_urls() {
    for (path, expected) in [
        ("/Users/a b/x.md", "file:///Users/a%20b/x.md"),
        ("/", "file:///"),
        ("/tmp/é", "file:///tmp/%C3%A9"),
    ] {
        assert_eq!(file_url_for_path(path, PathStyle::Posix), Ok(expected.into()), "{path}");
    }
}

#[test]
fn windows_drive_paths_become_file_urls() {
    for (path, expected) in [
        (r"C:\Users\a b\x.md", "file:///C:/Users/a%20b/x.md"),
        ("d:/v", "file:///d:/v"),
        ("C:\\", "file:///C:/"),
    ] {
        assert_eq!(file_url_for_path(path, PathStyle::Windows), Ok(expected.into()), "{path}");
    }
}

#[test]
fn windows_unc_paths_become_authority_urls() {
    for (path, expected) in [
        (r"\\server\docs\a b", "file://server/docs/a%20b"),
        ("//server/docs/a b", "file://server/docs/a%20b"),
        (r"\\höst\share name\é", "file://h%C3%B6st/share%20name/%C3%A9"),
    ] {
        assert_eq!(file_url_for_path(path, PathStyle::Windows), Ok(expected.into()), "{path}");
    }
}

#[test]
fn reserved_characters_are_encoded_in_segments() {
    assert_eq!(
        file_url_for_path("/a/%#?:+; z-._~AZaz09", PathStyle::Posix),
        Ok("file:///a/%25%23%3F%3A%2B%3B%20z-._~AZaz09".into())
    );
    assert_eq!(
        file_url_for_path(r"C:\a\%#?:+;", PathStyle::Windows),
        Ok("file:///C:/a/%25%23%3F%3A%2B%3B".into())
    );
}

#[test]
fn posix_refuses_non_absolute_paths() {
    for path in ["", "notes/x", "x", r"C:\x"] {
        assert_eq!(file_url_for_path(path, PathStyle::Posix), Err(BookmarkPathError::NotAbsolute), "{path}");
    }
}

#[test]
fn windows_refuses_non_absolute_and_incomplete_unc_paths() {
    for path in ["", "notes/x", "x", "C:foo", "C:", r"\foo", "/foo", r"\\server", "\\\\server\\", "//server", "//server/"] {
        assert_eq!(file_url_for_path(path, PathStyle::Windows), Err(BookmarkPathError::NotAbsolute), "{path}");
    }
}

#[test]
fn windows_refuses_device_and_verbatim_prefixes() {
    for path in [r"\\?\C:\x", r"\\.\C:\x"] {
        assert_eq!(file_url_for_path(path, PathStyle::Windows), Err(BookmarkPathError::UnsupportedForm), "{path}");
    }
}

fn decode_percent_escapes(text: &str) -> Vec<u8> {
    let mut bytes = text.bytes();
    let mut decoded = Vec::new();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next().unwrap()).to_digit(16).unwrap();
            let low = char::from(bytes.next().unwrap()).to_digit(16).unwrap();
            decoded.push(u8::try_from(high * 16 + low).unwrap());
        } else {
            decoded.push(byte);
        }
    }
    decoded
}

#[test]
fn percent_decoding_round_trips_absolute_path_bytes() {
    for (style, path, prefix) in [
        (PathStyle::Posix, "/", "file://"),
        (PathStyle::Posix, "/tmp/é", "file://"),
        (PathStyle::Posix, "/a b/%#?:+;", "file://"),
        (PathStyle::Posix, "/雪/🙂/a_b-~.txt", "file://"),
        (PathStyle::Posix, "//host/share", "file://"),
        (PathStyle::Windows, r"C:\", "file:///"),
        (PathStyle::Windows, r"C:\Users\a b\x.md", "file:///"),
        (PathStyle::Windows, "d:/é/%#?:+;", "file:///"),
        (PathStyle::Windows, r"\\server\docs\a b", "file:"),
        (PathStyle::Windows, "//höst/share/雪", "file:"),
    ] {
        let url = file_url_for_path(path, style).unwrap();
        let encoded_path = url.strip_prefix(prefix).unwrap();
        assert_eq!(decode_percent_escapes(encoded_path), path.replace('\\', "/").as_bytes(), "{path}");
    }
}
