// codechi:test zut
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

use super::holding_foreground_gate::holding_foreground_gate;
use genius_locus_kit::ForegroundGate;
use serving_lib::JsonValue;

type Body = fn() -> Result<&'static str, &'static str>;

#[test]
fn holding_foreground_gate_rows() {
    let fact = JsonValue::try_from(serde_json::json!({"name": "moot_fact_search"})).unwrap();
    let dream = JsonValue::try_from(serde_json::json!({"name": "moot_dream"})).unwrap();
    let returns: Body = || Ok("body");
    let fails: Body = || Err("failed");
    let panics: Body = || panic!("body panicked");
    let rows = [
        ("tools/call", Some(&fact), returns, true, Ok(Ok("body")), Some(1_700_000_000_123)),
        ("tools/call", Some(&fact), fails, true, Ok(Err("failed")), Some(1_700_000_000_123)),
        ("tools/call", Some(&fact), panics, true, Err(Some("body panicked")), Some(1_700_000_000_123)),
        ("tools/call", Some(&dream), returns, false, Ok(Ok("body")), None),
        ("ping", None, returns, false, Ok(Ok("body")), None),
    ];
    for (method, params, body, busy_in_body, outcome, last_left) in rows {
        let gate = ForegroundGate::default();
        let busy = Cell::new(None);
        let result = catch_unwind(AssertUnwindSafe(|| {
            holding_foreground_gate(&gate, method, params, || 1_700_000_000_123, || {
                busy.set(Some(gate.is_busy()));
                body()
            })
        }))
        .map_err(|payload| payload.downcast_ref::<&str>().copied());
        assert_eq!(busy.get(), Some(busy_in_body), "{method} {params:?} busy in body");
        assert_eq!(result, outcome, "{method} {params:?} outcome");
        assert_eq!(gate.last_left_millis(), last_left, "{method} {params:?} last left");
        assert!(!gate.is_busy(), "{method} {params:?} idle after");
    }
}
