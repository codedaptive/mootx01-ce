//! The parent's read of `GET /api/admin/estates` on the serving child, and the
//! check that every served estate is still open under a serving host.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use uuid::Uuid;

/// How long the parent waits for the admin listing's reply.
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

/// One `GET /api/admin/estates` entry, as the parent reads it.
pub(super) struct ListedEstate {
    estate_id: Uuid,
    /// `backend`: the open backend's word, or `closed` once the coordinator no
    /// longer holds the estate's handle (`read_snapshot/admin_estate_entries.rs`, `admin_entry`).
    backend: String,
    /// `mountState`: the coordinator's mount state for the handle, or `closed`.
    mount_state: String,
    /// `dutyState`: the rostered host's state, or `unhosted` (`EstateDutyState`).
    duty_state: String,
}

/// The duty states of a host that is serving or about to: the hosts start on their
/// own thread while the transport already answers, so the listing can see any of
/// the three. `stopped` (a host that stopped and closed its estate, or failed its
/// start) and `unhosted` (no host serves it) are not served states.
const SERVING_DUTY_STATES: [&str; 3] = ["notStarted", "starting", "running"];

/// Asserts that `listed` names exactly `expected`, in order, and that each entry is
/// an open SQLite estate the coordinator still holds as `mounted`, under a host that
/// is serving or about to. A handle closed by a skip (or a host stopped by one)
/// would list as `closed` (backend and mount state) or `stopped`.
pub(super) fn assert_served(listed: &[ListedEstate], expected: &[Uuid], stderr: &str) {
    let ids: Vec<Uuid> = listed.iter().map(|entry| entry.estate_id).collect();
    assert_eq!(ids, expected, "the listing must hold exactly the served estates; stderr:\n{stderr}");
    for entry in listed {
        assert_eq!(
            (entry.backend.as_str(), entry.mount_state.as_str()),
            ("SQLite", "mounted"),
            "estate {} must still be open in the coordinator; stderr:\n{stderr}",
            entry.estate_id
        );
        assert!(
            SERVING_DUTY_STATES.contains(&entry.duty_state.as_str()),
            "estate {} must be under a serving host, got dutyState {:?}; stderr:\n{stderr}",
            entry.estate_id,
            entry.duty_state
        );
    }
}

/// The entries `GET /api/admin/estates` lists on `port`, in listing order.
pub(super) fn admin_listing(port: u16) -> Vec<ListedEstate> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect to the serve");
    stream.set_read_timeout(Some(HTTP_TIMEOUT)).expect("read timeout");
    stream
        .write_all(b"GET /api/admin/estates HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n")
        .expect("send the request");
    let mut response = Vec::new();
    stream.read_to_end(&mut response).expect("read the reply");
    let text = String::from_utf8(response).expect("the reply is UTF-8");
    let (head, body) = text.split_once("\r\n\r\n").expect("the reply has a header terminator");
    assert!(head.starts_with("HTTP/1.1 200"), "the listing must answer 200; reply:\n{text}");
    let value: serde_json::Value = serde_json::from_str(body).expect("the listing is JSON");
    value["hosted"]
        .as_array()
        .expect("the listing has a hosted array")
        .iter()
        .map(|entry| {
            let word = |key: &str| -> String {
                entry[key].as_str().unwrap_or_else(|| panic!("an entry has a {key} string: {entry}")).to_owned()
            };
            ListedEstate {
                estate_id: Uuid::parse_str(&word("estateUUID")).expect("estateUUID is a UUID"),
                backend: word("backend"),
                mount_state: word("mountState"),
                duty_state: word("dutyState"),
            }
        })
        .collect()
}
