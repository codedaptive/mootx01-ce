// codechi:test zut
use super::default_skip_summary::emit_default_skip_summary;
use std::sync::{Arc, Mutex};

#[test]
fn emit_default_skip_summary_writes_one_line() {
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&captured);
    emit_default_skip_summary("drawers", "filedAt", Some(Arc::new(move |line| sink.lock().unwrap().push(line.to_owned()))));
    assert_eq!(
        *captured.lock().unwrap(),
        vec!["lenient scan skipped 1 row(s) in table 'drawers': column 'filedAt': value does not decode"]
    );
}
