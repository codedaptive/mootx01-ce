// codechi:test zit
//! A frozen serve of a PostgreSQL estate is refused, and both ports print the
//! same stderr line for it (Spec §7.3). Both Rust hosts (`aria-mcp` and
//! `mootx01 serve`) go through `aria_mcp::runtime::run`, which prints the
//! `ServerConfig::for_estate` error and exits with status 1.
//!
//! Integration (S-629): the refusal ends the process, so the test drives the
//! real entry point in a child process: the parent re-executes this test
//! binary with a child-mode variable set, running only
//! `frozen_postgres_refusal_child`, which calls `run` with a PostgreSQL estate.
//! The parent asserts the child exits with status 1 inside a hard timeout and
//! prints the exact line, and that the connection string's password never
//! reaches stderr. The refusal constant's own test is in the unit program
//! (`tests/frozen_postgres_refusal_line_tests.rs`).
//!
//! The connection string names a loopback port nothing listens on. A runtime
//! that did not refuse would reach the store and fail with a connection error
//! instead, so only the refusal line satisfies the assertion.

use std::process::{Command, Stdio};
use std::time::Duration;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::server::RuntimeEstate;

use crate::scratch;
use crate::expected_line::EXPECTED_LINE;
use scratch::ScratchDir;

/// Set in the child's environment; only then does the child test call `run`.
const CHILD_MODE_KEY: &str = "ARIA_MCP_FROZEN_POSTGRES_REFUSAL_CHILD";

/// Carries the connection string from the parent to the child, so both use
/// the same unused port.
const CHILD_CONN_KEY: &str = "ARIA_MCP_FROZEN_POSTGRES_REFUSAL_CONN";

/// The password in the child's connection string. It must never reach stderr.
const SECRET: &str = "frozen-refusal-secret";

/// How long the parent waits for the child to exit. The refusal comes before
/// any connection, in well under a second.
const CHILD_TIMEOUT: Duration = Duration::from_secs(60);

/// Child half. Without the child-mode variable it does nothing, so a normal
/// test run passes it trivially. With it, it serves a PostgreSQL estate
/// through the real entry point, which must refuse and exit the process.
#[test]
fn frozen_postgres_refusal_child() {
    if std::env::var(CHILD_MODE_KEY).ok().as_deref() != Some("1") {
        return;
    }
    eprintln!("frozen PostgreSQL refusal child entered");
    let connection_string = std::env::var(CHILD_CONN_KEY).expect("connection string from the parent");
    aria_mcp::runtime::run(
        "mootx01",
        "",
        None,
        RuntimeEstate::Postgresql { connection_string, opening: EstateOpening::TRANSIENT },
        false,
        1_700_000_000_000,
    );
    panic!("runtime::run returned instead of refusing the frozen PostgreSQL serve");
}

/// A loopback port with no listener: bind an ephemeral port, read it, and
/// release it.
fn unused_loopback_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral port");
    let port = listener.local_addr().expect("ephemeral port address").port();
    drop(listener);
    port
}

/// A scratch directory unique to this test, used as the child's home so it can
/// never touch the operator's install. The caller binds the guard for the whole
/// test, so the directory is removed after the child has exited.
fn scratch_home() -> ScratchDir {
    ScratchDir::new("aria-mcp-frozen-postgres-refusal")
}

#[test]
fn frozen_postgres_serve_prints_the_shared_line_and_exits_1() {
    let home = scratch_home();
    let connection_string = format!(
        "postgresql://nobody:{SECRET}@127.0.0.1:{}/none",
        unused_loopback_port()
    );
    let exe = std::env::current_exe().expect("current test binary");
    let child = Command::new(exe)
        .args(["--exact", "frozen_postgres_refusal_line_tests::frozen_postgres_refusal_child", "--nocapture"])
        .env(CHILD_MODE_KEY, "1")
        .env(CHILD_CONN_KEY, &connection_string)
        .env(EstatePosture::ENVIRONMENT_KEY, "1")
        // Stdio: the frozen HTTP refusal must not be what fires.
        .env_remove("MOOTX01_HTTP_PORT")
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
        panic!("frozen PostgreSQL serve did not exit within {CHILD_TIMEOUT:?}; stderr:\n{stderr_text}")
    });
    assert_eq!(
        status.code(),
        Some(1),
        "frozen PostgreSQL serve must exit with status 1; stderr:\n{stderr_text}"
    );
    assert!(
        stderr_text.lines().any(|line| line == "frozen PostgreSQL refusal child entered"),
        "the exact filter must enter the child body; stderr:\n{stderr_text}"
    );
    assert!(
        stderr_text.lines().any(|line| line == EXPECTED_LINE),
        "stderr must carry the line {EXPECTED_LINE:?} on a line of its own; stderr:\n{stderr_text}"
    );
    assert!(
        !stderr_text.contains(SECRET),
        "the connection string's password must never reach stderr; stderr:\n{stderr_text}"
    );
}
