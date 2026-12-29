// codechi:test zit
//! A PostgreSQL open error never carries the connection string or its password.
//!
//! A failed open returns its error text to the host, which prints it on stderr.
//! That text must carry neither the connection string nor the password in any
//! form the string may take: the raw string, the `{:?}` Debug form that
//! `format!` writes, the password as written, percent-decoded, or
//! percent-encoded, whether it is URL userinfo or a URL query `password`. The
//! message identifies the server by its host, or by `configured`.
//!
//! Each test opens a loopback port with no listener, so the open fails at its
//! connect and no PostgreSQL server is needed. The connect error from the
//! postgres crate does not echo the password, so these tests exercise the
//! redaction of the registry's own error text, the part that could carry the
//! connection string.
//!
//! The registry reads the posture from the process environment. A frozen open
//! is refused before the store is built, and that refusal carries no connection
//! string, so each test asserts the posture is unfrozen rather than passing on
//! the refusal. `frozen_postgres_open_tests.rs` covers the refusal itself.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::{RuntimeEstate, ServerConfig};

/// A loopback port with no listener: bind an ephemeral port, read it, and
/// release it.
fn unused_loopback_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral port");
    let port = listener.local_addr().expect("ephemeral port address").port();
    drop(listener);
    port
}

fn assert_unfrozen() {
    assert!(
        !EstatePosture::from_process_environment().is_frozen(),
        "run this test with MOOTX01_FROZEN unset"
    );
}

/// Asserts that `message` contains none of `forbidden`.
fn assert_no_secret(message: &str, forbidden: &[&str]) {
    for form in forbidden {
        assert!(!message.contains(form), "the error carries `{form}`: {message}");
    }
}

#[test]
fn new_postgres_with_error_carries_no_password_in_any_form() {
    assert_unfrozen();
    let url = format!("postgres://u:p%40ss%2Fw0rd@127.0.0.1:{}/db", unused_loopback_port());
    let message = match EstateRegistry::new_postgres_with(&url, "owner", EstateOpening::TRANSIENT) {
        Ok(_) => panic!("an open against a port with no listener must fail"),
        Err(message) => message,
    };
    assert_no_secret(&message, &[url.as_str(), "p%40ss%2Fw0rd", "p@ss/w0rd", "p%40ss%2fw0rd"]);
}

#[test]
fn new_postgres_with_error_carries_no_query_password_in_any_form() {
    assert_unfrozen();
    // The authority is `u@127.0.0.1` with no port, so nothing in it ends the
    // host at a `:`: the host text is cut only where the authority ends, at the
    // `?`. The port and the password both ride in the query. A host cut that
    // ignored `?` would carry `127.0.0.1?port=...&password=...` into the open
    // error and the printed host.
    let url = format!("postgres://u@127.0.0.1?port={}&password=p%40ss%2Fw0rd", unused_loopback_port());
    let message = match EstateRegistry::new_postgres_with(&url, "owner", EstateOpening::TRANSIENT) {
        Ok(_) => panic!("an open against a port with no listener must fail"),
        Err(message) => message,
    };
    assert_no_secret(&message, &[url.as_str(), "p%40ss%2Fw0rd", "p@ss/w0rd", "p%40ss%2fw0rd"]);
}

#[test]
fn error_host_stops_at_the_query_string() {
    assert_unfrozen();
    // No host in the authority: the host and port ride in the query, before
    // the password. The text the registry builds from the host must end at the
    // `?`, or it carries the whole query, password included.
    let url = format!(
        "postgres://u@?host=127.0.0.1&port={}&password=p%40ss%2Fw0rd",
        unused_loopback_port()
    );
    let message = match EstateRegistry::new_postgres_with(&url, "owner", EstateOpening::TRANSIENT) {
        Ok(_) => panic!("an open against a port with no listener must fail"),
        Err(message) => message,
    };
    assert_no_secret(&message, &[url.as_str(), "p%40ss%2Fw0rd", "p@ss/w0rd", "p%40ss%2fw0rd"]);
}

#[test]
fn register_postgres_error_carries_no_password_in_any_form() {
    assert_unfrozen();
    let url = format!("postgres://u:p%40ss%2Fw0rd@127.0.0.1:{}/db", unused_loopback_port());
    let mut registry = EstateRegistry::new_inmemory_bare();
    let message = registry
        .register_postgres(&url, "owner")
        .expect_err("a register against a port with no listener must fail");
    assert_no_secret(&message, &[url.as_str(), "p%40ss%2Fw0rd", "p@ss/w0rd", "p%40ss%2fw0rd"]);
}

#[test]
fn server_config_error_carries_no_quoted_password() {
    assert_unfrozen();
    // `"` in the password: the `{:?}` of the connection string writes it as
    // `\"`, which a replacement of the raw string alone does not match.
    let conn = format!(
        "host=127.0.0.1 port={} user=u password='a\"b' dbname=x",
        unused_loopback_port()
    );
    let message = match ServerConfig::for_estate(RuntimeEstate::Postgresql {
        connection_string: conn.clone(),
        opening: EstateOpening::TRANSIENT,
    }) {
        Ok(_) => panic!("an open against a port with no listener must fail"),
        Err(message) => message,
    };
    let debug = format!("{conn:?}");
    assert_no_secret(&message, &[conn.as_str(), &debug[1..debug.len() - 1], "a\"b", "a\\\"b"]);
}
