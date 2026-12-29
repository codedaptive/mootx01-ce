use super::client_proof::client_proof;
use super::in_memory_verifier_store::InMemoryVerifierStore;
use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_verifier::ManagerLaneVerifier;
use super::manager_lane_verifier_store::ManagerLaneVerifierStore;
use super::pbkdf2_sha256::pbkdf2_sha256;
use super::scram_keys::scram_keys;
use super::server_final::ServerFinal;
use crate::community::decode_base64::decode_base64;
use crate::community::encode_base64::encode_base64;
use serving_lib::{JSONRPCResponse, JsonValue};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) const PASSWORD: &str = "distinctive-Manager-password-93!";
pub(super) const NONCE: &str = "AQEBAQEBAQEBAQEBAQEBAQEB";

#[derive(Clone)]
pub(super) struct TestClock(Arc<Mutex<SystemTime>>);

impl TestClock {
    pub(super) fn new() -> Self { Self(Arc::new(Mutex::new(UNIX_EPOCH + Duration::from_secs(1000)))) }
    pub(super) fn now(&self) -> SystemTime { *self.0.lock().unwrap() }
    pub(super) fn advance(&self, seconds: u64) { *self.0.lock().unwrap() += Duration::from_secs(seconds); }
    pub(super) fn rewind(&self, seconds: u64) { *self.0.lock().unwrap() -= Duration::from_secs(seconds); }
}

pub(super) fn scripted_random() -> Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync> {
    let draws = Arc::new(Mutex::new((1..=240).map(|byte| vec![byte; 32]).collect::<VecDeque<_>>()));
    Arc::new(move |count| {
        let mut bytes = draws.lock().unwrap().pop_front().unwrap();
        bytes.truncate(count);
        bytes
    })
}

pub(super) fn gate_with_store(store: Arc<dyn ManagerLaneVerifierStore>, clock: TestClock) -> Arc<ManagerLaneGate> {
    Arc::new(ManagerLaneGate::new(store, 1, Arc::new(move || clock.now()), scripted_random()))
}

pub(super) fn test_gate() -> (Arc<ManagerLaneGate>, TestClock) {
    let clock = TestClock::new();
    (gate_with_store(Arc::new(InMemoryVerifierStore::default()), clock.clone()), clock)
}

pub(super) fn verifier(password: &str) -> ManagerLaneVerifier {
    let salt = vec![7; 16];
    let keys = scram_keys(&pbkdf2_sha256(password.as_bytes(), &salt, 1, 32).unwrap()).unwrap();
    ManagerLaneVerifier { algorithm: "scram-sha-256".into(), iterations: 1,
        salt, stored_key: keys.stored_key.to_vec(), server_key: keys.server_key.to_vec() }
}

pub(super) fn set_password(gate: &ManagerLaneGate, password: &str) {
    let verifier = verifier(password);
    let code = gate.open_setup_window().unwrap();
    gate.set_verifier(Some(&code), &verifier.salt, 1, &verifier.stored_key, &verifier.server_key).unwrap();
}

pub(super) fn first_message() -> String { format!("n,,n=,r={NONCE}") }

pub(super) fn client_final(server_first: &str, password: &str) -> String {
    let parts: Vec<_> = server_first.split(',').collect();
    let nonce = parts[0].strip_prefix("r=").unwrap();
    let salt = decode_base64(parts[1].strip_prefix("s=").unwrap()).unwrap();
    let rounds = parts[2].strip_prefix("i=").unwrap().parse().unwrap();
    let keys = scram_keys(&pbkdf2_sha256(password.as_bytes(), &salt, rounds, 32).unwrap()).unwrap();
    let without_proof = format!("c=biws,r={nonce}");
    let auth = format!("n=,r={NONCE},{server_first},{without_proof}");
    let proof = client_proof(&keys.client_key, &keys.stored_key, auth.as_bytes()).unwrap();
    format!("{without_proof},p={}", encode_base64(&proof))
}

pub(super) fn login(gate: &ManagerLaneGate, password: &str) -> ServerFinal {
    let first = gate.start_exchange(&first_message()).unwrap();
    let final_message = client_final(&first.server_first, password);
    gate.finish_exchange(&first.exchange, &final_message).unwrap()
}

pub(super) fn answer(name: &str) -> JSONRPCResponse {
    JSONRPCResponse::ok(JsonValue::Integer(1), JsonValue::String(name.into()))
}
