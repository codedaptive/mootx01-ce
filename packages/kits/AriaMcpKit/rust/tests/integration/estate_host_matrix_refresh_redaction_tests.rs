use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;
use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

#[test]
fn matrix_refresh_failure_line_redacts_connection_password() {
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Caller);
    config.launches_matrix_refresh = true;
    config.connection_secret = Some("host=h password=EstateQuiesced dbname=x".into());
    let registry = EstateRegistry::new_inmemory();
    let estate = open_transient_mount(&registry);
    estate.coord.lock().unwrap().quiesce(&estate.handle).unwrap();
    let mut host = EstateHost::new(estate, config);
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = Arc::clone(&lines);
    let (send, receive) = mpsc::channel();
    host.set_line_sink(Arc::new(move |line| {
        captured.lock().unwrap().push(line.to_owned());
        let _ = send.send(());
    }));
    host.start().unwrap();
    receive.recv_timeout(Duration::from_secs(10)).expect("matrix refresh must log a line");
    host.stop();
    let lines = lines.lock().unwrap();
    assert!(lines.iter().any(|line| line.contains("matrix refresh") && line.contains("failed") && line.contains("[REDACTED]")), "{lines:?}");
    assert!(lines.iter().all(|line| !line.contains("EstateQuiesced")), "{lines:?}");
}
