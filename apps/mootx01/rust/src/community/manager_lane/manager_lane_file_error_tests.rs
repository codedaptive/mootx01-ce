// codechi:test zut
use super::*;

#[test]
fn keeps_the_os_code() {
    let error = ManagerLaneFileError::io("write", &io::Error::from_raw_os_error(28));
    assert_eq!(error, ManagerLaneFileError { call: "write", code: 28 });
}

#[test]
fn an_error_without_an_os_code_is_zero() {
    let error = ManagerLaneFileError::io("decode", &io::Error::new(io::ErrorKind::InvalidData, "x"));
    assert_eq!(error, ManagerLaneFileError { call: "decode", code: 0 });
}
