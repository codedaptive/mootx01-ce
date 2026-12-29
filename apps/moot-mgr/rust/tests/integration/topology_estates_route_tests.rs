use std::path::PathBuf;

use serde_json::{json, Value};

use crate::common::{self, daemon_stub::{DaemonStub, StubResponse}};
use crate::http_gate_tests::{self as gate, TOKEN};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

pub(crate) struct Host {
    pub(crate) host: ResidentHost,
    pub(crate) dir: PathBuf,
}

impl Host {
    pub(crate) fn start(dir: PathBuf, daemon: Option<String>) -> Self {
        std::fs::create_dir_all(&dir).unwrap();
        let mut cfg = ResidentHostConfig::new(
            ManagerConfig::new(dir.join("stats.sqlite").to_string_lossy(), 604_800, 3600),
            0, TOKEN, common::control_socket_path("mt"), dir.join("estates").to_string_lossy(),
        );
        cfg.daemon_base = Some(daemon.unwrap_or_else(common::closed_loopback_daemon_base));
        if !dir.join("estates/db.key").exists() {
            common::seed_install_key(&cfg);
        }
        let mut host = ResidentHost::new(cfg, 1_700_000_000.0);
        host.start().unwrap();
        Self { host, dir }
    }

    pub(crate) fn fresh(daemon: Option<String>) -> Self {
        Self::start(std::env::temp_dir().join(format!("topology-{}", uuid::Uuid::new_v4())), daemon)
    }

    pub(crate) fn port(&self) -> u16 { self.host.bound_http_port() }
}

impl Drop for Host {
    fn drop(&mut self) { self.host.stop(); }
}

pub(crate) fn get(port: u16, path: &str) -> (String, Value) {
    let reply = gate::exchange(port, &gate::request("GET", path, &[("Host", "127.0.0.1")], b""));
    assert_eq!(reply.status_line, "HTTP/1.1 200 OK", "GET {path}: {}", reply.body_text());
    (reply.status_line.clone(), serde_json::from_str(&reply.body_text()).unwrap())
}

const ID: &str = "abcdef01-1234-5678-9abc-def012345678";
const ROWS: &str = r#"{"hosted":[{"estateUUID":"abcdef01-1234-5678-9abc-def012345678","estateName":"First","kind":"GLK","backend":"SQLite","mountState":"mounted"},{"estateUUID":"abcdef02-1234-5678-9abc-def012345678","estateName":"Second","kind":"GLK","backend":"SQLite","mountState":"mounted"}]}"#;

fn hosted() -> (Host, DaemonStub) {
    let daemon = DaemonStub::spawn(vec![("/api/admin/estates", StubResponse::json(200, ROWS))]);
    (Host::fresh(Some(daemon.base_url())), daemon)
}

fn snapshot(host: &Host, data: &str) {
    host.host.manager_handle().lock().unwrap().stats_store().unwrap()
        .write_topology_snapshot(&ID.to_ascii_uppercase(), 1_700_000_000.0, data, None).unwrap();
}

fn estates(host: &Host) -> Value {
    let (status, payload) = get(host.port(), "/api/topology/estates");
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert_eq!(payload["wireShape"], "topology-v4");
    payload
}

fn assert_pending(row: &Value) {
    assert_eq!(row["structurePending"], true);
    for key in ["drawerCount", "wingCount", "roomCount", "communityCount", "edgeCounts", "generatedTs"] {
        assert!(row.get(key).is_none(), "{key}: {row}");
    }
}

#[test]
fn estates_route_counts_snapshot() {
    let (host, _daemon) = hosted();
    snapshot(&host, r#"{"nodes":[{"nounType":0},{"nounType":0},{"nounType":0},{"nounType":1}],"wings":[{},{}],"rooms":[{},{},{}],"communities":[{},{}],"edges":[{"edgeType":"tunnel"},{"edgeType":"tunnel"},{"edgeType":"kgFact"},{"edgeType":"nmf_bond"},{"edgeType":"association"},{}],"structurePending":false,"generatedTs":"2023-11-14T22:13:20.000Z"}"#);
    let payload = estates(&host);
    assert_eq!(payload["estates"][0], json!({"id":ID,"label":"First","primary":true,"structurePending":false,"drawerCount":3,"wingCount":2,"roomCount":3,"communityCount":2,"edgeCounts":{"tunnel":2,"kgFact":1,"lattice":1},"generatedTs":"2023-11-14T22:13:20.000Z"}));
}

#[test]
fn estates_route_pending_without_snapshot() {
    let (host, _daemon) = hosted();
    let payload = estates(&host);
    assert_eq!(payload["estates"][0]["id"], ID);
    assert_pending(&payload["estates"][0]);
}

#[test]
fn estates_route_pending_snapshot() {
    let (host, _daemon) = hosted();
    snapshot(&host, r#"{"structurePending":true,"nodes":[{"nounType":0}],"communities":[{}],"edges":[],"generatedTs":"2023-11-14T22:13:20.000Z"}"#);
    assert_pending(&estates(&host)["estates"][0]);
}

#[test]
fn estates_route_primary_first_row() {
    let (host, _daemon) = hosted();
    let payload = estates(&host);
    assert_eq!(payload["estates"].as_array().unwrap().len(), 2);
    assert_eq!(payload["estates"][0]["id"], ID);
    assert_eq!(payload["estates"][0]["primary"], true);
    assert_eq!(payload["estates"][1]["id"], "abcdef02-1234-5678-9abc-def012345678");
    assert_eq!(payload["estates"][1]["primary"], false);
}

#[test]
fn estates_route_empty() {
    let host = Host::fresh(None);
    assert_eq!(estates(&host), json!({"wireShape":"topology-v4","estates":[]}));
}
