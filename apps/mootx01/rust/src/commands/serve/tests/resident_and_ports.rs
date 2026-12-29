// codechi:test zit
//! commands/serve/tests/resident_and_ports.rs — the stale-marker, port-hunt and port-probe tests.

use std::net::TcpListener;

use crate::commands::serve::hunt::hunt;
use crate::commands::serve::port_free::port_free;

/// A marker naming a process that is gone is stale, not a resident: the
/// serve must open the estate directly rather than forward to whatever
/// daemon is on the port.
#[test]
fn stale_pid_marker_is_not_a_live_resident() {
    let dir = std::env::temp_dir().join(format!("mootx01-stale-marker-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let marker = dir.join("estate.pid");
    // A pid no live process holds on any supported platform.
    std::fs::write(&marker, "999999\n").unwrap();
    assert!(super::live_resident(&marker).is_none());
    std::fs::write(&marker, std::process::id().to_string()).unwrap();
    assert!(super::live_resident(&marker).is_none(), "our own pid is never a resident");
    // A marker naming us with our own token and port parses to that port,
    // which is what another process would forward to.
    super::ResidentMarker::current(4321).write(&marker).unwrap();
    assert_eq!(super::ResidentMarker::read(&marker).and_then(|m| m.port), Some(4321));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hunt_skips_a_busy_port() {
    // Occupy a port, then hunt starting at it: hunt must return a
    // different (higher) free port.
    let holder = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let busy = holder.local_addr().unwrap().port();
    let found = hunt(busy, 10).expect("a free port within 10 of any port");
    assert_ne!(found, busy);
    assert!(found > busy);
}

#[test]
fn port_free_reflects_occupancy() {
    let holder = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let busy = holder.local_addr().unwrap().port();
    assert!(!port_free(busy), "an occupied port must report not-free");
    drop(holder);
    // The OS may not release the listener's port synchronously on drop
    // (notably on Windows), so poll briefly for it to become rebindable
    // rather than asserting it instantly.
    let mut freed = false;
    for _ in 0..100 {
        if port_free(busy) {
            freed = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(freed, "a released port must become free");
}
