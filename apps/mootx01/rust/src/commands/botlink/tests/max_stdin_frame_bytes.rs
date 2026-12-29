// codechi:test zut
use super::super::*;

#[test]
fn bl01_stdin_cap_matches_daemon_body_limit() {
    // Derived, not invented: the daemon's max_body_bytes
    // default is 4 MiB on both verticals, so a larger frame is refused by
    // the receiving end regardless. If that default moves, this moves.
    assert_eq!(MAX_STDIN_FRAME_BYTES, 4 * 1024 * 1024);
}
