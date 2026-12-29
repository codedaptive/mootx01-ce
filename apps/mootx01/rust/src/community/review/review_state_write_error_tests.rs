// codechi:test zut
use crate::community::review::ReviewStateWriteError;

#[test]
fn io_display_includes_underlying_error_text() {
    let error = ReviewStateWriteError::Io(std::io::Error::other("permission sentinel"));
    assert_eq!(error.to_string(), "io failed: permission sentinel");
}

#[test]
fn encode_display_includes_underlying_error_text() {
    let error = ReviewStateWriteError::Encode(serde_json::Error::io(std::io::Error::other("invalid json sentinel")));
    assert_eq!(error.to_string(), "encode failed: invalid json sentinel");
}
