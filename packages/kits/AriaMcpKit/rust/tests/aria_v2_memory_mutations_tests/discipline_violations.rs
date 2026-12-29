// codechi:test rit
use std::{collections::BTreeMap, sync::Arc};

use genius_locus_kit::VerbError;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use aria_mcp::v2::memory_mutations::*;

use crate::test_support;
use test_support::SelectedV2Session;

use super::support::{arguments, Authority, Lower, MEMORY};

/// LocusKit's S-40 refusal text, as `require_active_for_adjective_correction` writes it.
const S40_REASON: &str = "adjective correction refused: the drawer is not active";

/// A typed discipline violation whose reason carries no gate-table sentinel
/// (the validator's reasons, e.g. "invalid transition") maps to the generic
/// `Unavailable`: nothing from the reason reaches the refusal.
#[test]
fn typed_discipline_violation_without_gate_text_is_mutation_unavailable() {
    let lower = Lower {
        fail_mutate: Some(VerbError::DisciplineViolation {
            verb: "mutate".to_owned(), from: 3, to: 5, reason: "invalid transition".to_owned(),
        }),
        ..Lower::default()
    };
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority::default(), lower);
    let request = V2UpdateMemoryRequest::decode(&arguments([
        ("memory_id", JsonValue::String(MEMORY.to_owned())),
        ("mutation", JsonValue::String("confirm".to_owned())),
    ])).unwrap();

    assert_eq!(service.update(request), Err(V2MemoryMutationError::Unavailable));
    assert_eq!(*calls.lock().unwrap(), ["mutate"]);

    // Public-path phase: `revive` on an active row raises a typed
    // `DisciplineViolation` whose reason names the live state and carries no
    // gate sentinel. This independently checks the renderer's `Unavailable`
    // arm: the fixed `mutation_unavailable` message, not retryable.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "an active memory that revive will not touch");
    let result = public_update(&session, &id, "revive");
    assert_eq!(result["isError"], serde_json::json!(true), "{result}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "mutation_unavailable", "{result}");
    assert_eq!(error["message"], "The requested mutation is unavailable in the selected estate.", "{result}");
    assert_eq!(error["retryable"], false, "{result}");
}

/// A typed discipline violation whose reason carries the gate table's sentinel
/// (`illegal state transition: <state> --<verb>-->`) maps to `GateRefused` with
/// the shared phrase for the caller's verb.
#[test]
fn typed_discipline_violation_with_gate_text_is_gate_refused() {
    let lower = Lower {
        fail_mutate: Some(VerbError::DisciplineViolation {
            verb: "mutate".to_owned(), from: 3, to: 5,
            reason: "illegal state transition: accepted --reject-->".to_owned(),
        }),
        ..Lower::default()
    };
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority::default(), lower);
    let request = V2UpdateMemoryRequest::decode(&arguments([
        ("memory_id", JsonValue::String(MEMORY.to_owned())),
        ("mutation", JsonValue::String("reject".to_owned())),
    ])).unwrap();

    assert_eq!(
        service.update(request),
        Err(V2MemoryMutationError::GateRefused(
            "reject failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them".to_owned(),
        )),
    );
    assert_eq!(*calls.lock().unwrap(), ["mutate"]);

    // Public-path adjunct: `reject` on an active row is refused at the store's
    // gate, not by a typed `DisciplineViolation`. This independently checks
    // the renderer's `GateRefused` arm and non-retryable wire refusal; the
    // typed accepted/reject mapper phase above pins the accepted-state phrase.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "an active memory the gate will not reject");
    let result = public_update(&session, &id, "reject");
    assert_eq!(result["isError"], serde_json::json!(true), "{result}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "gate_refused", "{result}");
    assert_eq!(error["message"], "reject failed: cannot reject an active memory; contest or withdraw it first", "{result}");
    assert_eq!(error["retryable"], false, "{result}");
}

/// A `correct_sensitivity` request on an arbitrary memory, with the value `elevated`.
fn correct_sensitivity_request() -> V2UpdateMemoryRequest {
    V2UpdateMemoryRequest::decode(&arguments([
        ("memory_id", JsonValue::String(MEMORY.to_owned())),
        ("mutation", JsonValue::String("correct_sensitivity".to_owned())),
        ("sensitivity", JsonValue::String("elevated".to_owned())),
    ])).unwrap()
}

/// Each `correct_sensitivity` vector carries LocusKit's S-40 reason text yet stays
/// `Unavailable`: none has `from == to` on a defined non-active state. The reason
/// text is not the classification key.
///
/// Raw 5 is unassigned: no state is named 5. Its equal endpoints do not decode to
/// a defined non-active state, so no gate-refusal phrase is built for it.
#[test]
fn non_s40_discipline_violation_stays_mutation_unavailable() {
    for (from, to) in [(18, 0), (0, 0), (5, 5)] {
        let lower = Lower {
            fail_mutate: Some(VerbError::DisciplineViolation {
                verb: "mutate".to_owned(), from, to, reason: S40_REASON.to_owned(),
            }),
            ..Lower::default()
        };
        let calls = Arc::clone(&lower.calls);
        let service = V2MemoryMutationService::new(Authority::default(), lower);

        assert_eq!(service.update(correct_sensitivity_request()), Err(V2MemoryMutationError::Unavailable),
            "from {from} to {to}");
        assert_eq!(*calls.lock().unwrap(), ["mutate"], "from {from} to {to}");
    }
}

/// A typed S-40 discipline violation (`from == to` on the withdrawn raw 18) is
/// preserved through `V2LowerFailure::from_verb_error` and answers `gate_refused`
/// with the shared gate-table withdrawn phrase for `correct_sensitivity`.
#[test]
fn s40_discipline_violation_is_gate_refused_through_the_lower() {
    let lower = Lower {
        fail_mutate: Some(VerbError::DisciplineViolation {
            verb: "mutate".to_owned(), from: 18, to: 18, reason: S40_REASON.to_owned(),
        }),
        ..Lower::default()
    };
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority::default(), lower);

    assert_eq!(
        service.update(correct_sensitivity_request()),
        Err(V2MemoryMutationError::GateRefused(
            "correct_sensitivity failed: the memory's current state (withdrawn) does not allow this mutation; check it with moot_memory_search".to_owned(),
        )),
    );
    assert_eq!(*calls.lock().unwrap(), ["mutate"]);
}

/// Captures an active drawer through the direct GLK seam and returns its id.
fn capture_active(session: &SelectedV2Session, content: &str) -> String {
    use locus_kit::default_wings::DEFAULT_WING_NAME;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let mut frame = CaptureFrame::new(content, CaptureChannel::Actuator, "mutation-refusal-tests",
        LatticeAnchor::udc("000"), "mutation-refusal-tests", "default");
    frame.wing = Some(DEFAULT_WING_NAME.to_string());
    let coord = session.coord.lock().unwrap();
    coord.capture(&session.default.handle, frame, aria_mcp::dispatch::wall_now())
        .expect("direct capture must succeed").id
}

/// Sends `moot_update_memory` through the real dispatcher and returns the rendered reply.
fn public_update(session: &SelectedV2Session, memory_id: &str, mutation: &str) -> serde_json::Value {
    let mut args = BTreeMap::new();
    args.insert("memory_id".to_string(), JsonValue::try_from(serde_json::json!(memory_id)).unwrap());
    args.insert("mutation".to_string(), JsonValue::try_from(serde_json::json!(mutation)).unwrap());
    let result = session.call("moot_update_memory", &args)
        .expect("a refusal is a tool result, not a JSON-RPC error");
    serde_json::to_value(&result).unwrap()
}
