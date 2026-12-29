// codechi:test zit
use super::bookmark_for_path::bookmark_for_path;
use super::bookmark_path_error::BookmarkPathError;
use super::path_style::PathStyle;

#[test]
fn bookmark_is_standard_padded_base64_of_the_file_url() {
    for (path, style, expected) in [
        ("/a", PathStyle::Posix, "ZmlsZTovLy9h"),
        ("/", PathStyle::Posix, "ZmlsZTovLy8="),
        ("/tmp/é", PathStyle::Posix, "ZmlsZTovLy90bXAvJUMzJUE5"),
        (r"C:\Users\a b\x.md", PathStyle::Windows, "ZmlsZTovLy9DOi9Vc2Vycy9hJTIwYi94Lm1k"),
        (r"\\server\docs\a b", PathStyle::Windows, "ZmlsZTovL3NlcnZlci9kb2NzL2ElMjBi"),
    ] {
        assert_eq!(bookmark_for_path(path, style), Ok(expected.into()), "{path}");
    }
}

#[test]
fn bookmark_propagates_path_refusals() {
    assert_eq!(bookmark_for_path("notes/x", PathStyle::Posix), Err(BookmarkPathError::NotAbsolute));
    assert_eq!(bookmark_for_path(r"\\?\C:\x", PathStyle::Windows), Err(BookmarkPathError::UnsupportedForm));
}
