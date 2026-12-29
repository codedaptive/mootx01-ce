// codechi:test zit
//! The frozen posture never writes to the estate, on any backend.
//!
//! Coverage, all under `MOOTX01_FROZEN=1`:
//!   1. `EstateRegistry::new_postgres_with` is refused with
//!      `FROZEN_POSTGRES_OPEN_REFUSED` before the store is built. The
//!      connection string names a port nothing listens on, so an open that
//!      reached the store would fail with a connection error instead; the
//!      refusal must not carry the connection string.
//!   2. `EstateRegistry::register_postgres` is refused the same way.
//!
//! The registry reads the process-global posture. The test re-executes its
//! body in a fresh child before changing it, so concurrent registry readers
//! in the main harness cannot observe the temporary frozen setting.

use aria_mcp::estate_posture::EstatePosture;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry, FROZEN_POSTGRES_OPEN_REFUSED};

/// A loopback port with no listener: bind an ephemeral port, read it, and
/// release it. A store that got as far as connecting would get a refused
/// connection there, never the frozen refusal.
fn unused_loopback_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral port");
    let port = listener.local_addr().expect("ephemeral port address").port();
    drop(listener);
    port
}

#[test]
fn frozen_opens_are_refused_before_they_write() {
    // MOOTX01_FROZEN is read by registry opens and Dispatcher::new and inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
    assert!(EstatePosture::from_process_environment().is_frozen());

    let conn_str = format!("host=127.0.0.1 port={} user=nobody dbname=none", unused_loopback_port());

    // 1. The default PostgreSQL open.
    let err = match EstateRegistry::new_postgres_with(&conn_str, "owner", EstateOpening::TRANSIENT) {
        Ok(_) => panic!("a frozen PostgreSQL open must be refused"),
        Err(e) => e,
    };
    assert_eq!(err, FROZEN_POSTGRES_OPEN_REFUSED, "new_postgres_with refusal text");
    assert!(!err.contains(&conn_str), "the refusal must not carry the connection string");

    // 2. An additional PostgreSQL estate on a registry that needs no server.
    let mut registry = EstateRegistry::new_inmemory_bare();
    let err = registry
        .register_postgres(&conn_str, "owner")
        .expect_err("a frozen register_postgres must be refused");
    assert_eq!(err, FROZEN_POSTGRES_OPEN_REFUSED, "register_postgres refusal text");
    assert!(!err.contains(&conn_str), "the refusal must not carry the connection string");

    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
}
