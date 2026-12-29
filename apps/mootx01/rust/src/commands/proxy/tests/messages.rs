// codechi:test rit
use std::time::Duration;

use aria_mcp::mootx01_serving_profile::mootx01_serving_profile;
use serving_lib::{proxy_wait_for_daemon, Logger};

use super::support::SharedBuf;
use crate::commands::proxy::daemon_port::daemon_port;
use crate::commands::proxy::probe_read_timeout::PROBE_READ_TIMEOUT;
use crate::commands::proxy::proxy_logger::ProxyLogger;
use crate::commands::proxy::proxy_message::ProxyMessage;
use crate::commands::proxy::wait_endpoint::wait_endpoint;

#[test]
fn proxy_message_logs_byte_exact_through_proxy_logger() {
    let rows = [
        (
            ProxyMessage::DaemonUrlRefused("http://example.com:4242".into()),
            "mootx01 proxy: '--daemon-url' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://example.com:4242'.\n",
        ),
        (ProxyMessage::Bridging(4242), "mootx01 proxy: bridging stdio ↔ http://127.0.0.1:4242\n"),
        (
            ProxyMessage::StdinReadError("stream did not contain valid UTF-8".into()),
            "mootx01 proxy: stdin read error: stream did not contain valid UTF-8\n",
        ),
        (ProxyMessage::StdinClosed, "mootx01 proxy: stdin closed, exiting\n"),
    ];
    for (message, expected) in rows {
        let log = SharedBuf::default();
        ProxyLogger::new(log.clone()).log(&message.to_string());
        assert_eq!(log.text(), expected, "{message:?}");
    }
}

#[test]
fn daemon_port_takes_a_loopback_url_or_the_resolved_port() {
    let rows = [
        (Some("http://127.0.0.1:4242"), Ok(4242)),
        (
            Some("http://example.com:4242"),
            Err(ProxyMessage::DaemonUrlRefused("http://example.com:4242".into())),
        ),
        (None, Ok(5151)),
    ];
    for (url, expected) in rows {
        assert_eq!(daemon_port(url, || 5151), expected, "{url:?}");
    }
    assert_eq!(
        daemon_port(Some("http://example.com:4242"), || 5151).unwrap_err().to_string(),
        "mootx01 proxy: '--daemon-url' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://example.com:4242'."
    );
}

#[test]
fn proxy_wait_for_daemon_logs_swift_text_once_through_proxy_logger() {
    let log = SharedBuf::default();
    let up = proxy_wait_for_daemon(
        "http://127.0.0.1:4242",
        &mut |_, _| Err("connection refused".into()),
        &mut |_| Ok(()),
        &ProxyLogger::new(log.clone()),
        &mootx01_serving_profile(),
    );
    assert!(!up);
    assert_eq!(
        log.text(),
        "mootx01 proxy: daemon not up yet at http://127.0.0.1:4242 — waiting (large estates take ~30 s to start)\n\
         mootx01 proxy: daemon not responding at http://127.0.0.1:4242 after 2 min — is mootx01 running? (start with: mootx01 serve --http 4242)\n"
    );
}

#[test]
fn wait_endpoint_prints_the_url_as_given_or_the_loopback_default() {
    let rows = [
        (Some("http://localhost:4242"), 4242, "http://localhost:4242"),
        (None, 5151, "http://127.0.0.1:5151"),
    ];
    for (url, port, expected) in rows {
        assert_eq!(wait_endpoint(url.map(String::from), port), expected, "{url:?}");
    }
}

#[test]
fn probe_read_timeout_is_60_seconds() {
    assert_eq!(PROBE_READ_TIMEOUT, Duration::from_secs(60));
}
