// codechi:test zut
use super::skip_log::SkipLog;
use std::sync::{Arc, Mutex};

#[test]
fn skip_log_summary_cases() {
    let cases: [(&str, Vec<(&str, &str, Option<&str>)>, Option<&str>); 3] = [
        ("nothing recorded", Vec::new(), None),
        (
            "worked example",
            vec![
                ("filedAt", "timestamp does not parse", None),
                ("id", "uuid does not parse", None),
                ("filedAt", "timestamp does not parse", None),
                (
                    "filedAt",
                    "timestamp is outside 0001-9999",
                    Some("+58432-12-25T03:04:25.000Z"),
                ),
                (
                    "filedAt",
                    "timestamp is outside 0001-9999",
                    Some("-00010-01-01T00:00:00.000Z"),
                ),
            ],
            Some("lenient scan skipped 5 row(s) in table 'drawers': column 'filedAt': timestamp does not parse; column 'id': uuid does not parse; column 'filedAt': timestamp is outside 0001-9999; first out-of-range timestamp: +58432-12-25T03:04:25.000Z"),
        ),
        (
            "one record without timestamp",
            vec![("filedAt", "timestamp does not parse", None)],
            Some("lenient scan skipped 1 row(s) in table 'drawers': column 'filedAt': timestamp does not parse"),
        ),
    ];

    for (name, records, expected) in cases {
        let mut log = SkipLog::new("drawers");
        for (column, failure, timestamp) in records {
            log.record(column, failure, timestamp);
        }
        assert_eq!(log.summary(), expected.map(str::to_owned), "{name}");
    }
}

#[test]
fn skip_log_emit_cases() {
    let cases: [(&str, Vec<(&str, &str, Option<&str>)>, Vec<&str>); 2] = [
        ("nothing recorded", Vec::new(), Vec::new()),
        (
            "records",
            vec![
                ("id", "uuid does not parse", None),
                ("id", "uuid does not parse", None),
            ],
            vec!["lenient scan skipped 2 row(s) in table 'drawers': column 'id': uuid does not parse"],
        ),
    ];

    for (name, records, expected) in cases {
        let captured = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = Arc::clone(&captured);
        let mut log = SkipLog::with_sink("drawers", Arc::new(move |line| sink.lock().unwrap().push(line.to_owned())));
        for (column, failure, timestamp) in records {
            log.record(column, failure, timestamp);
        }
        log.emit();
        assert_eq!(*captured.lock().unwrap(), expected, "{name}");
    }
}
