use std::io::ErrorKind;
use std::time::Duration;

use mootx01_cli::core::daemon_client::post_frame_within;

use crate::support::silent_listener;

#[test]
fn post_frame_within_times_out_on_a_silent_listener() {
    let (port, listener) = silent_listener();
    let kind = post_frame_within(port, b"{}", Duration::from_millis(100))
        .expect_err("a silent listener must time out")
        .kind();
    assert!(matches!(kind, ErrorKind::WouldBlock | ErrorKind::TimedOut), "{kind:?}");
    listener.join().unwrap();
}
