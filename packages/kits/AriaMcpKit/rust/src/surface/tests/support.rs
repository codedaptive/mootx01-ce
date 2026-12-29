//! Setup for the surface unit tests: running a typed mutation the way the dispatcher
//! does, from the argument object a caller sends, and the fixture readers, instant
//! checks, mutation driver and row seeding the test files use.

use crate::surface::*;

/// Runs a typed mutation as the dispatcher does: through `run_memory_mutation`
/// with the argument object the request decodes from (`wire_arguments`).
pub(super) fn run_typed_mutation(
    request: MemoryMutationRequest,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
    posture: crate::estate_posture::EstatePosture,
    surfaced_recall_ledger: &crate::surfaced_recall_ledger::SurfacedRecallLedger,
    sensitivity_ledger: &crate::sensitivity_grant_ledger::SensitivityGrantLedger,
) -> Result<serde_json::Value, JSONRPCError> {
    let arguments = wire_arguments(&request);
    run_memory_mutation(request, &arguments, registry, meta, now_millis, posture, surfaced_recall_ledger, sensitivity_ledger)
}

/// The argument object a caller sends for `request`: its ids, its mutation
/// or decision, a move's placement, a link's relationship, and `proposed`
/// only when the link asks for a proposal (the decoder reads an omitted
/// `proposed` as false). Optional notes, reasons and estates are omitted.
pub(super) fn wire_arguments(request: &MemoryMutationRequest) -> serde_json::Value {
    use crate::v2::memory_mutations::V2TunnelDecision;
    match request {
        MemoryMutationRequest::Update(update) =>
            json!({"memory_id": update.memory_id.to_string(), "mutation": update.mutation.wire_name()}),
        MemoryMutationRequest::Withdraw(withdraw) => json!({"memory_id": withdraw.memory_id.to_string()}),
        MemoryMutationRequest::Erase(erase) =>
            json!({"memory_id": erase.memory_id.to_string(), "confirmation": erase.confirmation}),
        MemoryMutationRequest::Confirm(confirm) => json!({"memory_id": confirm.memory_id.to_string()}),
        MemoryMutationRequest::Move(moved) =>
            json!({"memory_id": moved.memory_id.to_string(), "wing": moved.wing, "room": moved.room}),
        MemoryMutationRequest::Link(link) => {
            let mut arguments = json!({
                "from_id": link.from_id.to_string(), "to_id": link.to_id.to_string(), "relationship": link.relationship,
            });
            if link.proposed {
                arguments["proposed"] = json!(true);
            }
            arguments
        }
        MemoryMutationRequest::Review(review) => json!({
            "tunnel_id": review.tunnel_id.to_string(),
            "decision": match review.decision {
                V2TunnelDecision::Accept => "accept",
                V2TunnelDecision::Endorse => "endorse",
                V2TunnelDecision::Reject => "reject",
            },
        }),
    }
}

/// The ordered tool names of a `catalog_variants` entry in the shared
/// conformance fixture (Tests/Conformance/aria_v2_mission02_vectors.json).
/// The fixture is the committed catalog, so pinning the names to it fails
/// on any catalog change the fixture was not regenerated for.
pub(super) fn fixture_variant_names(id: &str) -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the rust crate sits beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_mission02_vectors.json");
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read the mission02 fixture"))
            .expect("the mission02 fixture is JSON");
    let variant = fixture["catalog"]["catalog_variants"]
        .as_array()
        .expect("catalog_variants is an array")
        .iter()
        .find(|variant| variant["id"] == id)
        .unwrap_or_else(|| panic!("fixture variant {id}"));
    variant["tools"]
        .as_array()
        .expect("variant tools is an array")
        .iter()
        .map(|name| name.as_str().expect("tool name is text").to_string())
        .collect()
}

pub(super) fn names(values: &[serde_json::Value]) -> Vec<String> {
    values.iter().map(|value| value["name"].as_str().expect("named").to_string()).collect()
}

/// Records one whole-second check. The mismatch is collected rather than
/// asserted at once, so one run names every site that floors wrongly.
pub(super) fn expect_instant(mismatches: &mut Vec<String>, site: &str, actual: &str, expected: &str) {
    if actual != expected {
        mismatches.push(format!("{site}: expected {expected}, rendered {actual}"));
    }
}

/// The text at a JSON pointer. An absent field reads `<missing>`, which
/// never equals an expected instant, so an absent field is a mismatch.
pub(super) fn rendered<'a>(value: &'a serde_json::Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(serde_json::Value::as_str).unwrap_or("<missing>")
}

/// Drive one typed mutation through `run_memory_mutation` on the
/// default in-memory estate of `registry`.
pub(super) fn ever_accepted_call(
    registry: &crate::estate_registry::EstateRegistry,
    request: MemoryMutationRequest,
    now: i64,
) -> serde_json::Value {
    use crate::estate_posture::EstatePosture;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    run_typed_mutation(
        request, registry, &meta, now, EstatePosture::Live, &SurfacedRecallLedger::new(),
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("the call renders")
}

/// Helper: seed a row and raise its sensitivity to Restricted.
/// Returns the drawer's UUID (hyphenated lowercase).
pub(super) fn seed_restricted(registry: &crate::estate_registry::EstateRegistry, content: &str) -> String {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    const NOW: i64 = 1_700_000_000_000_i64;
    let id = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &registry.default.handle,
            CaptureFrame::new(content, CaptureChannel::Typed, "default",
                LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };
    {
        let coord = registry.coord.lock().expect("coord lock");
        coord.mutate_at(
            &registry.default.handle, &id,
            MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, NOW,
        ).expect("raise sensitivity to Restricted");
    }
    id
}
