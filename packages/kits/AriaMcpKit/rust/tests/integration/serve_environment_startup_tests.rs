// codechi:test zit
//! A child process drives `aria_mcp::runtime::run` with an invalid HTTP port.
//! The runtime refuses the port before opening the default estate.

use std::process::{Command, Stdio};
use std::time::Duration;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::server::RuntimeEstate;

use crate::scratch::ScratchDir;

/// Set in the child's environment; only then does the child test call `run`.
const PORT_CHILD_MODE_KEY: &str = "ARIA_MCP_INVALID_HTTP_PORT_CHILD";

/// The banner the child passes to `run`; the refusal line starts with it.
const BANNER: &str = "mootx01";

/// The invalid port value the child serves with.
const INVALID_PORT: &str = "not-a-port";

/// How long the parent waits for the child to exit. A runtime that accepted
/// the value would serve until killed, so the timeout is the failure.
const CHILD_TIMEOUT: Duration = Duration::from_secs(60);

/// Without the child-mode variable this test does nothing. With it,
/// it serves through the real entry point, which must refuse the port and exit.
#[test]
fn invalid_http_port_child() {
    if std::env::var(PORT_CHILD_MODE_KEY).ok().as_deref() != Some("1") {
        return;
    }
    eprintln!("invalid HTTP port child entered");
    aria_mcp::runtime::run(
        BANNER,
        "",
        None,
        RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT },
        false,
        1_700_000_000_000,
    );
    panic!("runtime::run returned instead of refusing the invalid MOOTX01_HTTP_PORT");
}

/// An invalid `MOOTX01_HTTP_PORT` prints the fatal refusal with the banner
/// and raw value, then exits with status 1.
#[test]
fn invalid_http_port_fails_startup() {
    let home = ScratchDir::new("aria-mcp-invalid-http-port");
    let exe = std::env::current_exe().expect("current test binary");
    let child = Command::new(exe)
        .args(["--exact", "serve_environment_startup_tests::invalid_http_port_child", "--nocapture"])
        .env(PORT_CHILD_MODE_KEY, "1")
        .env_remove(EstatePosture::ENVIRONMENT_KEY)
        .env("MOOTX01_HTTP_PORT", INVALID_PORT)
        .env("HOME", home.path())
        .env("TMPDIR", home.path())
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn child test binary");

    let (status, _stdout, stderr) = crate::reexec::wait_for_output(child, CHILD_TIMEOUT);
    let status = status.unwrap_or_else(|| {
        panic!("the invalid port was not refused: child still running after {CHILD_TIMEOUT:?}; stderr:\n{stderr}")
    });
    assert!(
        stderr.lines().any(|line| line == "invalid HTTP port child entered"),
        "the exact filter must enter the child body; stderr:\n{stderr}"
    );
    assert_eq!(status.code(), Some(1), "an invalid port must exit with status 1; stderr:\n{stderr}");
    let expected = "mootx01 fatal: MOOTX01_HTTP_PORT='not-a-port' is not a valid TCP port (0\u{2013}65535).";
    assert!(
        stderr.lines().any(|line| line == expected),
        "stderr must carry the refusal line {expected:?}; stderr:\n{stderr}"
    );
}
