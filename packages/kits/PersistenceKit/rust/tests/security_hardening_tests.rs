// codechi:test zit
//! Security hardening tests for the Rust port.
//!
//! Identifier guard: caller-supplied column names must be rejected when they
//! contain characters outside [A-Za-z_][A-Za-z0-9_]*.
//!
//! Notification isolation: row and blob change events must not reach observers
//! when the transaction is rolled back.
//!
//! Hash-on-write: `update` and `upsert` on an existing row must hash the full
//! committed row (current state merged with incoming values, excluding
//! `content_hash`), not just the partial SET dict or incoming values.

mod support;
mod support_blob;
mod support_hash;
mod support_dsn;
mod support_sqlite;
mod identifier_guard;
mod notification;
mod hash_on_write;
mod key_file;
mod tls_sslmode;
mod sqlite_injection;
mod encrypted_handles;

// `postgres_tls_mode_env_parsing` stays in this root file: it reruns itself in a child
// process by its exact test path, `security_hardening_tests::postgres_tls_mode_env_parsing`.

// ─────────────────────────────────────────────────────────────────
// PostgreSQL TLS config knob and transport
//
// The postgres-native-tls = "0.5" crate has been approved (C-1 exception
// in the Rust PostgreSQL TLS seam) and is compiled in.
// Pool::open_connection wires Prefer and Require through a real
// MakeTlsConnector (platform TLS stack).
//
// Two concerns are covered here:
//  1. Env-var parsing: PostgresTlsMode::from_env() → correct variant.
//  2. Transport wired: Prefer and Require attempt a real network connection.
//     Against a non-existent host (127.0.0.1:9999) the connection is refused
//     (ECONNREFUSED on loopback), yielding BackendError, not
//     InvalidConfiguration. That distinction shows the transport is wired.
// ─────────────────────────────────────────────────────────────────

// Every PostgreSQL open reads ARIA_MCP_POSTGRES_TLS. Run the original parsing
// and transport assertions in an exact-filtered child of this shared program:
// its environment mutations cannot race with parent-process PostgreSQL tests.
// The marker prevents recursion; checking the child's status propagates child
// assertion failures. Requiring "running 1 test" rejects a stale exact filter:
// libtest exits successfully even when the filter matches no tests.
#[test]
fn postgres_tls_mode_env_parsing() {
    const CHILD_MARKER: &str = "PERSISTENCEKIT_TLS_MODE_TEST_CHILD";
    if std::env::var_os(CHILD_MARKER).is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args([
                "security_hardening_tests::postgres_tls_mode_env_parsing",
                "--exact",
                "--test-threads=1",
            ])
            .env(CHILD_MARKER, "1")
            .output()
            .expect("run TLS mode assertions in child process");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("running 1 test"),
            "TLS mode child failed ({:?})\nstdout:\n{}\nstderr:\n{}",
            output.status,
            stdout,
            String::from_utf8_lossy(&output.stderr),
        );
        return;
    }

    use persistence_kit::postgres_tls::PostgresTlsMode;

    // ── env-var → mode mapping ────────────────────────────────────────

    // Absent → Prefer (safe default: attempts TLS, falls back to plaintext —
    // no connection refused on old servers that don't support TLS, but
    // encrypts when the server agrees).
    std::env::remove_var("ARIA_MCP_POSTGRES_TLS");
    assert_eq!(PostgresTlsMode::from_env(), PostgresTlsMode::Prefer);

    // disable → Disable
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "disable") };
    assert_eq!(PostgresTlsMode::from_env(), PostgresTlsMode::Disable);

    // require → Require
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "require") };
    assert_eq!(PostgresTlsMode::from_env(), PostgresTlsMode::Require);

    // prefer (explicit) → Prefer
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "prefer") };
    assert_eq!(PostgresTlsMode::from_env(), PostgresTlsMode::Prefer);

    // Unrecognised value → Prefer (safe default, not Disable).
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "yes_please") };
    assert_eq!(PostgresTlsMode::from_env(), PostgresTlsMode::Prefer);

    std::env::remove_var("ARIA_MCP_POSTGRES_TLS");

    // ── Transport is wired for Prefer and Require ───────────────────────
    //
    // Prefer and Require attempt a real TLS connection. Against a non-existent
    // host (127.0.0.1 port 9999, unlikely to have a listening server) the connection
    // is refused by the OS (ECONNREFUSED), which maps to StorageError::BackendError.
    // The key assertion: the error is NOT InvalidConfiguration, so the transport is
    // compiled in and no fail-closed stub is in the path.
    use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
    use persistence_kit::error::StorageError;
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

    let dummy_url = "postgres://127.0.0.1:9999/test_tls_probe";
    let probe_schema = SchemaDeclaration::new(
        "TlsProbe",
        1,
        vec![TableDeclaration::new(
            "probe",
            vec![ColumnDeclaration::uuid("id")],
            vec!["id".to_string()],
        )],
    );

    // Prefer mode: connection should fail with BackendError (network), not
    // InvalidConfiguration (transport missing).
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "prefer") };
    let storage_prefer = PostgresStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: dummy_url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("PostgresStorage::new must not fail (no I/O at construction)");
    let err_prefer = storage_prefer
        .open(&probe_schema)
        .expect_err("connection to non-existent host must fail");
    assert!(
        matches!(err_prefer, StorageError::BackendError { .. }),
        "Prefer mode must attempt a real connection (BackendError), \
         not return InvalidConfiguration (transport stub). Got: {:?}",
        err_prefer
    );

    // Require mode: same assertion — real connection attempt, not stub.
    unsafe { std::env::set_var("ARIA_MCP_POSTGRES_TLS", "require") };
    let storage_require = PostgresStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: dummy_url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("PostgresStorage::new must not fail (no I/O at construction)");
    let err_require = storage_require
        .open(&probe_schema)
        .expect_err("connection to non-existent host must fail");
    assert!(
        matches!(err_require, StorageError::BackendError { .. }),
        "Require mode must attempt a real TLS connection (BackendError), \
         not return InvalidConfiguration (transport stub). Got: {:?}",
        err_require
    );

    std::env::remove_var("ARIA_MCP_POSTGRES_TLS");
}
