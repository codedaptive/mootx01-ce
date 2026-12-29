use serde_json::{json, Value};

use crate::http_gate_tests as gate;
use crate::topology_estates_route_tests::{get, Host};

fn post(port: u16, path: &str, body: &str, authorized: bool) -> (String, Value) {
    let auth = gate::bearer();
    let length = body.len().to_string();
    let mut headers = vec![("Host", "127.0.0.1"), ("Content-Type", "application/json"), ("Content-Length", length.as_str())];
    if authorized { headers.push(("Authorization", auth.as_str())); }
    let reply = gate::exchange(port, &gate::request("POST", path, &headers, body.as_bytes()));
    (reply.status_line.clone(), serde_json::from_str(&reply.body_text()).unwrap())
}

const PATH: &str = "/api/control/topology/default-view";

#[test]
fn default_view_config_default() {
    let host = Host::fresh(None);
    let (status, config) = get(host.port(), "/api/config");
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert_eq!(config["topologyDefaultView"], "b");
}

#[test]
fn default_view_control_requires_token() {
    let host = Host::fresh(None);
    let (status, _) = post(host.port(), PATH, r#"{"view":"b"}"#, false);
    assert_eq!(status, "HTTP/1.1 401 Unauthorized");
}

#[test]
fn default_view_control_sets_known_view() {
    for view in ["b", "a"] {
        let host = Host::fresh(None);
        let (status, body) = post(host.port(), PATH, &json!({"view": view}).to_string(), true);
        assert_eq!(status, "HTTP/1.1 200 OK", "{view}");
        assert_eq!(body, json!({"ok":true,"detail":format!("topology default view: {view}")}));
        assert_eq!(get(host.port(), "/api/config").1["topologyDefaultView"], view);
        let prefs: Value = serde_json::from_slice(&std::fs::read(host.dir.join("stats-prefs.json")).unwrap()).unwrap();
        assert_eq!(prefs["topologyDefaultView"], view);
    }
}

#[test]
fn default_view_control_refuses_unknown() {
    let host = Host::fresh(None);
    assert_eq!(get(host.port(), "/api/config").1["topologyDefaultView"], "b");
    for body in [r#"{"view":"zz"}"#, r#"{"view":"A"}"#, "{}"] {
        let (status, result) = post(host.port(), PATH, body, true);
        assert_eq!(status, "HTTP/1.1 400 Bad Request", "{body}");
        assert_eq!(result, json!({"ok":false,"detail":"unknown topology view"}), "{body}");
        assert_eq!(get(host.port(), "/api/config").1["topologyDefaultView"], "b");
        assert!(!host.dir.join("stats-prefs.json").exists(), "{body}");
    }
}

#[test]
fn default_view_survives_restart_with_retention() {
    let host = Host::fresh(None);
    let dir = host.dir.clone();
    assert_eq!(post(host.port(), PATH, r#"{"view":"a"}"#, true).0, "HTTP/1.1 200 OK");
    assert_eq!(post(host.port(), "/api/control/retention", r#"{"seconds":3600}"#, true).0, "HTTP/1.1 200 OK");
    let prefs: Value = serde_json::from_slice(&std::fs::read(dir.join("stats-prefs.json")).unwrap()).unwrap();
    assert_eq!(prefs, json!({"topologyDefaultView":"a","retentionWindow":3600}));
    drop(host);
    let restarted = Host::start(dir, None);
    assert_eq!(get(restarted.port(), "/api/config").1["topologyDefaultView"], "a");
    assert_eq!(get(restarted.port(), "/api/config").1["retentionSeconds"], 3600);
}
