// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;
use crate::core::paths::{read_port_file, write_port_file};

#[test]
fn port_file_round_trip() {
    let dir = ScratchDir::new("mootx01-paths");
    let f = daemon_port_file(&dir);
    write_port_file(&f, 4242).unwrap();
    assert_eq!(read_port_file(&f), Some(4242));
    assert_eq!(read_port_file(&dir.join("absent")), None);
}
