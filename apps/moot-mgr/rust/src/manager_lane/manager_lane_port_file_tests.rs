// codechi:test zut
use super::manager_lane_port_file::ManagerLanePortFile;

#[test]
fn maximum_is_16_bytes() {
    assert_eq!(ManagerLanePortFile::MAXIMUM_BYTES, 16);
}

#[test]
fn valid_ports() {
    for (input, port) in [("8080", 8080), ("8080\n", 8080), ("0000000000008080", 8080)] {
        assert_eq!(ManagerLanePortFile::port(input.as_bytes()), Some(port), "{input:?}");
    }
}

#[test]
fn invalid_ports() {
    for input in ["0", "", "80a", "65536", "00000000000008080"] {
        assert_eq!(ManagerLanePortFile::port(input.as_bytes()), None, "{input:?}");
    }
}
