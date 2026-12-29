// codechi:test zit
use crate::community::manager_lane::manager_lane_file_error::ManagerLaneFileError;
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;
use crate::community::manager_lane::manager_lane_verifier::ManagerLaneVerifier;
use crate::community::manager_lane::manager_lane_verifier_store::ManagerLaneVerifierStore;
use std::sync::{Arc, Mutex};

#[test]
fn malformed_exchange_messages_are_refused() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    for first in [format!("y,,n=,r={NONCE}"), format!("n,,n=user,r={NONCE}"),
        "n,,n=,r=YQ==".into(), "n,,n=,r=not-base64!".into()] {
        assert_eq!(gate.start_exchange(&first).err(), Some(ManagerLaneRefusal::ExchangeMalformed));
    }
    for final_message in ["c=eSws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
                          "c=biws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="] {
        let first = gate.start_exchange(&first_message()).unwrap();
        assert_eq!(gate.finish_exchange(&first.exchange, final_message).err(), Some(ManagerLaneRefusal::ExchangeMalformed));
    }
}

#[test]
fn seventeenth_exchange_evicts_oldest() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    let exchanges: Vec<_> = (0..17).map(|_| gate.start_exchange(&first_message()).unwrap()).collect();
    let old_final = client_final(&exchanges[0].server_first, PASSWORD);
    assert_eq!(gate.finish_exchange(&exchanges[0].exchange, &old_final).err(), Some(ManagerLaneRefusal::ExchangeInvalid));
    for exchange in &exchanges[1..=16] {
        let message = client_final(&exchange.server_first, PASSWORD);
        assert!(gate.finish_exchange(&exchange.exchange, &message).is_ok());
    }
}

struct HeldLoadStore {
    verifier: Mutex<Option<ManagerLaneVerifier>>,
    on_load: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl ManagerLaneVerifierStore for HeldLoadStore {
    fn load(&self) -> Result<Option<ManagerLaneVerifier>, ManagerLaneFileError> {
        let value = self.verifier.lock().unwrap().clone();
        let callback = self.on_load.lock().unwrap().take();
        if let Some(callback) = callback { callback(); }
        Ok(value)
    }
    fn save(&self, value: ManagerLaneVerifier) -> Result<(), ManagerLaneFileError> {
        *self.verifier.lock().unwrap() = Some(value);
        Ok(())
    }
}

#[test]
fn reset_during_start_load_refuses_the_exchange() {
    let store = Arc::new(HeldLoadStore { verifier: Mutex::new(None), on_load: Mutex::new(None) });
    let gate = gate_with_store(store.clone(), TestClock::new());
    set_password(&gate, PASSWORD);
    let reset_gate = gate.clone();
    *store.on_load.lock().unwrap() = Some(Box::new(move || set_password(&reset_gate, "replacement-password")));
    assert_eq!(gate.start_exchange(&first_message()).err(), Some(ManagerLaneRefusal::ExchangeInvalid));
    let first = gate.start_exchange(&first_message()).unwrap();
    let message = client_final(&first.server_first, "replacement-password");
    assert!(gate.finish_exchange(&first.exchange, &message).is_ok());
}
