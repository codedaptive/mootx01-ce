// codechi:test zut
use std::path::PathBuf;

#[test]
fn served_marker_precedes_non_nil_mount_markers() {
    assert_eq!(
        super::markers(
            Some(PathBuf::from("/markers/served")),
            vec![Some(PathBuf::from("/markers/a")), None, Some(PathBuf::from("/markers/b"))],
            Some(PathBuf::from("/markers/port")),
        ),
        vec![PathBuf::from("/markers/served"), PathBuf::from("/markers/a"), PathBuf::from("/markers/b"), PathBuf::from("/markers/port")]
    );
}

#[test]
fn absent_served_marker_keeps_mount_marker() {
    assert_eq!(super::markers(None, vec![Some(PathBuf::from("/markers/a"))], None), vec![PathBuf::from("/markers/a")]);
}

#[test]
fn served_marker_without_mounts() {
    assert_eq!(super::markers(Some(PathBuf::from("/markers/served")), vec![], None), vec![PathBuf::from("/markers/served")]);
}

#[test]
fn no_markers_produces_empty_list() {
    assert_eq!(super::markers(None, vec![None], None), Vec::<PathBuf>::new());
}

#[test]
fn port_file_comes_last() {
    assert_eq!(
        super::markers(Some(PathBuf::from("/markers/served")), vec![Some(PathBuf::from("/markers/a"))], Some(PathBuf::from("/markers/daemon.port"))),
        vec![PathBuf::from("/markers/served"), PathBuf::from("/markers/a"), PathBuf::from("/markers/daemon.port")]
    );
}
