// codechi:test zit
//! A frozen serve never writes to the estate, on any transport. The resident
//! HTTP transport starts the Autonomic Governor and its duties, which write
//! the estate, so `aria_mcp::runtime::run` refuses to start when the posture
//! is frozen (`MOOTX01_FROZEN=1`) and `MOOTX01_HTTP_PORT` is set.
//!
//! Integration (S-629): the refusal ends the process (`std::process::exit(1)`),
//! so the test drives the real entry point in a child process: the parent
//! re-executes this test binary with a child-mode variable set, running only
//! `frozen_http_refusal_child`, which calls `run` directly. The parent asserts
//! the child exits with status 1, inside a hard timeout, and prints the
//! refusal line. A runtime that does not refuse serves HTTP until killed, so
//! the timeout is the failure. The refusal rule and its message text are
//! pinned in the unit program (`tests/frozen_http_refusal_tests.rs`).

use std::process::{Command, Stdio};
use std::time::Duration;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::runtime::frozen_http_refusal_message;
use aria_mcp::server::RuntimeEstate;

use crate::scratch;
use scratch::ScratchDir;

/// Set in the child's environment; only then does the child test call `run`.
const CHILD_MODE_KEY: &str = "ARIA_MCP_FROZEN_HTTP_REFUSAL_CHILD";

/// The banner the child passes to `run`; the refusal line starts with it.
/// `mootx01` is what the shipping Rust `aria-mcp` host passes
/// (`apps/aria-mcp-server/rust/src/main.rs`).
const BANNER: &str = "mootx01";

/// How long the parent waits for the child to exit. A refusing runtime exits
/// before the estate is opened, in well under a second; a runtime that serves
/// never exits.
const CHILD_TIMEOUT: Duration = Duration::from_secs(60);

/// Child half. Without the child-mode variable it does nothing, so a normal
/// test run passes it trivially. With it, it serves through the real entry
/// point, which must refuse and exit the process.
#[test]
fn frozen_http_refusal_child() {
    if std::env::var(CHILD_MODE_KEY).ok().as_deref() != Some("1") {
        return;
    }
    eprintln!("frozen HTTP refusal child entered");
    aria_mcp::runtime::run(
        BANNER,
        "",
        None,
        RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT },
        false,
        1_700_000_000_000,
    );
    panic!("runtime::run returned instead of refusing the frozen HTTP serve");
}

/// A scratch directory unique to this test, used as the child's home so it can
/// never touch the operator's install. The caller binds the guard for the whole
/// test, so the directory is removed after the child has exited.
fn scratch_home() -> ScratchDir {
    ScratchDir::new("aria-mcp-frozen-http-refusal")
}

#[test]
fn frozen_serve_over_http_is_refused_before_serving() {
    let home = scratch_home();
    let exe = std::env::current_exe().expect("current test binary");
    let child = Command::new(exe)
        .args(["--exact", "frozen_http_refusal_tests::frozen_http_refusal_child", "--nocapture"])
        .env(CHILD_MODE_KEY, "1")
        .env(EstatePosture::ENVIRONMENT_KEY, "1")
        // Port 0: if the runtime did not refuse it would bind an ephemeral
        // loopback port and serve, without colliding with anything.
        .env("MOOTX01_HTTP_PORT", "0")
        .env("HOME", home.path())
        // Any temp file the child writes lands in the guard's directory too.
        .env("TMPDIR", home.path())
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn child test binary");

    let (status, _stdout_text, stderr_text) = crate::reexec::wait_for_output(child, CHILD_TIMEOUT);

    let status = status.unwrap_or_else(|| {
        panic!(
            "frozen HTTP serve was not refused: child still serving after {CHILD_TIMEOUT:?}; stderr:\n{stderr_text}"
        )
    });
    assert_eq!(
        status.code(),
        Some(1),
        "frozen HTTP serve must exit with status 1; stderr:\n{stderr_text}"
    );
    assert!(
        stderr_text.lines().any(|line| line == "frozen HTTP refusal child entered"),
        "the exact filter must enter the child body; stderr:\n{stderr_text}"
    );
    let expected = frozen_http_refusal_message(BANNER);
    assert!(
        stderr_text.contains(&expected),
        "stderr must carry the refusal line {expected:?}; stderr:\n{stderr_text}"
    );
}
