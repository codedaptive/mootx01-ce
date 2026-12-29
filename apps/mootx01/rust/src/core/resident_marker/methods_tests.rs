// codechi:test zit
use super::*;

#[test]
fn marker_round_trips_and_a_bare_pid_still_parses() {
    let marker = ResidentMarker { pid: 4242, start_token: Some(1_758_400_000_123_456), port: Some(4243) };
    assert_eq!(marker.file_text(), "4242\n1758400000123456\n4243\n");
    assert_eq!(ResidentMarker::parse(&marker.file_text()), Some(marker));
    assert_eq!(ResidentMarker::parse("4242\n"), Some(ResidentMarker { pid: 4242, start_token: None, port: None }));
    assert_eq!(ResidentMarker::parse("4242"), Some(ResidentMarker { pid: 4242, start_token: None, port: None }));
    assert_eq!(ResidentMarker::parse("not-a-pid\n"), None);
    assert_eq!(ResidentMarker::parse("0\n"), None);
    // A port is written only under a token, so the line positions are fixed.
    assert_eq!(ResidentMarker { pid: 7, start_token: None, port: Some(9) }.file_text(), "7\n");
}
