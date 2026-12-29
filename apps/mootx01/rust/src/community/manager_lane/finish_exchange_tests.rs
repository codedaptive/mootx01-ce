// codechi:test zit
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;

#[test]
fn exchange_authenticates_and_proves_server() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    let first = gate.start_exchange(&first_message()).unwrap();
    assert_eq!(first.server_first, "r=AQEBAQEBAQEBAQEBAQEBAQEBAgICAgICAgICAgICAgICAgIC,s=BwcHBwcHBwcHBwcHBwcHBw==,i=1");
    let final_message = "c=biws,r=AQEBAQEBAQEBAQEBAQEBAQEBAgICAgICAgICAgICAgICAgIC,p=WL2cwfXKjUy5K9w+LZ451sR06oxHOyGC6VeiGiuKQWg=";
    let result = gate.finish_exchange(&first.exchange, final_message).unwrap();
    assert_eq!(result.server_final, "v=I8j32HFmmNYBGIbVFu33WXu0trv/W3ArlcsSU+lF7aY=");
    assert_eq!(result.token, "BAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQ");
    assert_eq!(result.expires_in, 1800);
    assert!(gate.authenticate(Some(&result.token)).is_ok());
}

#[test]
fn wrong_proof_counts_toward_throttle() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    for _ in 0..5 {
        let first = gate.start_exchange(&first_message()).unwrap();
        let final_message = client_final(&first.server_first, "wrong password");
        assert_eq!(gate.finish_exchange(&first.exchange, &final_message).err(), Some(ManagerLaneRefusal::ProofWrong));
    }
    assert_eq!(gate.start_exchange(&first_message()).err(), Some(ManagerLaneRefusal::Throttled { retry_after_seconds: 30 }));
}

#[test]
fn throttled_finish_leaves_exchange_open() {
    let (gate, clock) = test_gate();
    set_password(&gate, PASSWORD);
    clock.advance(1);
    let open = gate.start_exchange(&first_message()).unwrap();
    let correct = client_final(&open.server_first, PASSWORD);
    clock.rewind(1);
    for _ in 0..5 {
        let first = gate.start_exchange(&first_message()).unwrap();
        let wrong = client_final(&first.server_first, "wrong password");
        assert_eq!(gate.finish_exchange(&first.exchange, &wrong).err(), Some(ManagerLaneRefusal::ProofWrong));
    }
    for _ in 0..2 {
        assert_eq!(gate.finish_exchange(&open.exchange, &correct).err(), Some(ManagerLaneRefusal::Throttled { retry_after_seconds: 30 }));
    }
    clock.advance(30);
    assert!(gate.finish_exchange(&open.exchange, &correct).is_ok());
}

#[test]
fn exchange_is_single_use_and_expires() {
    let (gate, clock) = test_gate();
    set_password(&gate, PASSWORD);
    let first = gate.start_exchange(&first_message()).unwrap();
    let final_message = client_final(&first.server_first, PASSWORD);
    assert!(gate.finish_exchange(&first.exchange, &final_message).is_ok());
    assert_eq!(gate.finish_exchange(&first.exchange, &final_message).err(), Some(ManagerLaneRefusal::ExchangeInvalid));
    let second = gate.start_exchange(&first_message()).unwrap();
    let second_final = client_final(&second.server_first, PASSWORD);
    clock.advance(30);
    assert_eq!(gate.finish_exchange(&second.exchange, &second_final).err(), Some(ManagerLaneRefusal::ExchangeInvalid));
}
