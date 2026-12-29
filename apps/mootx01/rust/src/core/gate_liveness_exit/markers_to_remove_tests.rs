// codechi:test zut
use std::path::PathBuf;

#[test]
fn markers_to_remove_subtracts_kept_copies() {
    let cases = [
        (
            "skipped mount survives",
            vec!["/s/estate.pid", "/a/estate.pid", "/b/estate.pid", "/s/daemon.port"],
            vec!["/b/estate.pid"],
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
        ),
        (
            "served directory repeat removes estate once",
            vec!["/s/estate.pid", "/s/estate.pid", "/s/daemon.port"],
            vec!["/s/estate.pid"],
            vec!["/s/estate.pid", "/s/daemon.port"],
        ),
        (
            "last matching copy is removed",
            vec!["/s/estate.pid", "/a/estate.pid", "/s/estate.pid", "/s/daemon.port"],
            vec!["/s/estate.pid"],
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
        ),
        (
            "two repeats are not deduplicated",
            vec!["/s/estate.pid", "/s/estate.pid", "/s/estate.pid", "/s/daemon.port"],
            vec!["/s/estate.pid", "/s/estate.pid"],
            vec!["/s/estate.pid", "/s/daemon.port"],
        ),
        (
            "nothing kept",
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
            vec![],
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
        ),
        (
            "unlisted path kept",
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
            vec!["/b/estate.pid"],
            vec!["/s/estate.pid", "/a/estate.pid", "/s/daemon.port"],
        ),
    ];
    for (name, listed, kept, expected) in cases {
        let listed: Vec<PathBuf> = listed.into_iter().map(PathBuf::from).collect();
        let kept: Vec<PathBuf> = kept.into_iter().map(PathBuf::from).collect();
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(super::markers_to_remove(&listed, &kept), expected, "{name}");
    }
}
