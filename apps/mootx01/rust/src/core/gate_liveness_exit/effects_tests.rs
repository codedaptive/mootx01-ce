// codechi:test zit
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[test]
fn report_writes_one_newline_without_logging() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let bytes = Arc::new(Mutex::new(Vec::<u8>::new()));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        |_| {},
        { let events = events.clone(); move |line: &str| events.lock().unwrap().push(line.into()) },
        { let bytes = bytes.clone(); move |data: &[u8]| { bytes.lock().unwrap().extend_from_slice(data); Ok(()) } },
        |_| Ok(()),
        |_| {},
    );
    (effects.write_report)("x");
    assert_eq!(*bytes.lock().unwrap(), b"x\n");
    assert!(events.lock().unwrap().is_empty());
}

#[test]
fn report_write_failure_is_logged_and_returns() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        |_| {},
        { let events = events.clone(); move |line: &str| events.lock().unwrap().push(line.into()) },
        |_| Err(io::Error::other("closed stdout")),
        |_| Ok(()),
        |_| {},
    );
    (effects.write_report)("x");
    assert_eq!(*events.lock().unwrap(), ["gate-liveness: last-exit report not written: closed stdout"]);
}

#[test]
fn missing_marker_is_silent() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        |_| {},
        { let events = events.clone(); move |line: &str| events.lock().unwrap().push(line.into()) },
        |_| Ok(()),
        |_| Err(io::Error::from(io::ErrorKind::NotFound)),
        |_| {},
    );
    (effects.remove_file)(Path::new("/markers/missing"));
    assert!(events.lock().unwrap().is_empty());
}

#[test]
fn other_marker_failure_is_logged() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        |_| {},
        { let events = events.clone(); move |line: &str| events.lock().unwrap().push(line.into()) },
        |_| Ok(()),
        |_| Err(io::Error::other("closed stdout")),
        |_| {},
    );
    (effects.remove_file)(Path::new("/markers/first"));
    assert_eq!(*events.lock().unwrap(), ["gate-liveness: marker not removed: /markers/first: closed stdout"]);
}

#[test]
fn hand_off_delegates_work_and_terminate_passes_code() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let pending = Arc::new(Mutex::new(None::<Box<dyn FnOnce() + Send>>));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        { let events = events.clone(); let pending = pending.clone(); move |work| {
            events.lock().unwrap().push("detached".into());
            *pending.lock().unwrap() = Some(work);
        } },
        |_| {},
        |_| Ok(()),
        |_| Ok(()),
        { let events = events.clone(); move |code| events.lock().unwrap().push(format!("exit {code}")) },
    );
    (effects.hand_off)({ let events = events.clone(); Box::new(move || events.lock().unwrap().push("work".into())) });
    assert_eq!(*events.lock().unwrap(), ["detached"]);
    pending.lock().unwrap().take().unwrap()();
    (effects.terminate)(75);
    assert_eq!(*events.lock().unwrap(), ["detached", "work", "exit 75"]);
}
