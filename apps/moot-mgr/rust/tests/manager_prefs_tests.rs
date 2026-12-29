// codechi:test zit
// manager_prefs_tests.rs — ManagerPrefs, the prefs sidecar: its path, decode and encode.
//
// Expected values are the contract's: `{"retentionWindow": <seconds>, "topologyDefaultView":
// "<view id>"}`, each key optional; decode never fails and keeps a window only as a positive
// whole number (3600 or 3600.0), dropping a fraction, a non-positive or non-number window
// and a non-string view; encode writes only the present keys.

use moot_mgr::manager_prefs::ManagerPrefs;

fn prefs(window: Option<i64>, view: Option<&str>) -> ManagerPrefs {
    ManagerPrefs { retention_window: window, topology_default_view: view.map(str::to_string) }
}

#[test]
fn manager_prefs_path_for() {
    let rows = [
        ("/data/stats.sqlite", "/data/stats-prefs.json"),
        ("/data/alpha.sqlite", "/data/alpha-prefs.json"),
        ("/data/beta.sqlite", "/data/beta-prefs.json"),
        ("moot-mgr.sqlite", "moot-mgr-prefs.json"),
    ];
    for (store, expected) in rows {
        assert_eq!(ManagerPrefs::path_for(store), std::path::PathBuf::from(expected), "{store}");
    }
}

#[test]
fn manager_prefs_decode() {
    let rows: [(Option<&str>, ManagerPrefs); 14] = [
        (None, prefs(None, None)),
        (Some(""), prefs(None, None)),
        (Some("not json"), prefs(None, None)),
        (Some("[3600]"), prefs(None, None)),
        (Some(r#"{"retentionWindow":3600}"#), prefs(Some(3600), None)),
        (Some(r#"{"topologyDefaultView":"b"}"#), prefs(None, Some("b"))),
        (Some(r#"{"retentionWindow":7200,"topologyDefaultView":"zz"}"#), prefs(Some(7200), Some("zz"))),
        (Some(r#"{"retentionWindow":0,"topologyDefaultView":"b"}"#), prefs(None, Some("b"))),
        (Some(r#"{"retentionWindow":-5}"#), prefs(None, None)),
        (Some(r#"{"retentionWindow":3600.0}"#), prefs(Some(3600), None)),
        (Some(r#"{"retentionWindow":2520.5}"#), prefs(None, None)),
        (Some(r#"{"retentionWindow":1e300}"#), prefs(None, None)),
        (Some(r#"{"retentionWindow":"3600","topologyDefaultView":7}"#), prefs(None, None)),
        (Some(r#"{"retentionWindow":60,"topologyDefaultView":null,"other":1}"#), prefs(Some(60), None)),
    ];
    for (data, expected) in rows {
        assert_eq!(ManagerPrefs::decode(data.map(str::as_bytes)), expected, "{data:?}");
    }
}

#[test]
fn manager_prefs_encoded() {
    let rows = [
        (prefs(None, None), "{}"),
        (prefs(Some(3600), None), r#"{"retentionWindow":3600}"#),
        (prefs(None, Some("b")), r#"{"topologyDefaultView":"b"}"#),
        (prefs(Some(3600), Some("b")), r#"{"retentionWindow":3600,"topologyDefaultView":"b"}"#),
    ];
    for (value, expected) in rows {
        assert_eq!(String::from_utf8(value.encoded()).unwrap(), expected, "{value:?}");
        assert_eq!(ManagerPrefs::decode(Some(&value.encoded())), value, "round trip {value:?}");
    }
}
