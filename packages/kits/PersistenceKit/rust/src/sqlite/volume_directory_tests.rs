// codechi:test zut
use super::volume_directory;
use std::path::Path;

#[test]
fn volume_directory_rows() {
    let rows = [
        ("empty", "", None),
        ("memory", ":memory:", None),
        ("memory with options", ":memory:?cache=shared", None),
        ("bare file", "estate.sqlite", Some(".")),
        ("absolute file", "/tmp/x/estate.sqlite", Some("/tmp/x")),
        ("file in root", "/estate.sqlite", Some("/")),
        ("relative file", "rel/dir/estate.sqlite", Some("rel/dir")),
        ("inner dot", "/a/./b", Some("/a")),
        ("trailing dot slash", "x/./", Some(".")),
        ("double slash", "a//b", Some("a")),
        ("leading dot", "./estate.sqlite", Some(".")),
        ("root", "/", None),
    ];
    for (name, path, expected) in rows {
        assert_eq!(volume_directory(path), expected.map(Path::new), "{name}");
    }
}
