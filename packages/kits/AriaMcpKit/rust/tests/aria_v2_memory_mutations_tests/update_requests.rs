// codechi:test rit
use std::sync::Arc;

use serving_lib::JsonValue;
use aria_mcp::v2::caller_binding::V2CallerBinding;
use aria_mcp::v2::memory_mutations::*;
use aria_mcp::v2::trusted_user::TrustedUser;

use super::support::{arguments, uuid, Authority, Lower, MEMORY, TUNNEL};

#[test]
fn every_advertised_update_mutation_reaches_its_matching_lower_kind() {
    let lower = Lower::default();
    let updates = Arc::clone(&lower.updates);
    let service = V2MemoryMutationService::new(Authority { caller_binding: Some(V2CallerBinding::User(TrustedUser::for_testing())), ..Authority::default() }, lower);
    let padded_subject = format!(" {}", "x".repeat(120));
    let requests = [
        ("confirm", None, None, None, None, V2UpdateMutation::Confirm),
        ("reject", None, None, None, None, V2UpdateMutation::Reject),
        ("contest", None, None, None, Some("audit note"), V2UpdateMutation::Contest),
        ("resolve", None, None, None, None, V2UpdateMutation::Resolve),
        ("supersede", None, None, None, None, V2UpdateMutation::Supersede),
        ("revive", None, None, None, None, V2UpdateMutation::Revive),
        ("accept", None, None, None, None, V2UpdateMutation::Accept),
        ("set_subject", Some("  Typed subject  "), None, None, None, V2UpdateMutation::SetSubject("Typed subject".to_owned())),
        ("set_subject", Some(padded_subject.as_str()), None, None, None, V2UpdateMutation::SetSubject("x".repeat(120))),
        ("correct_sensitivity", None, Some("restricted"), None, None, V2UpdateMutation::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Restricted)),
        ("correct_exportability", None, None, Some("public"), None, V2UpdateMutation::CorrectExportability(locus_kit::adjectives::AdjectiveExportability::Public)),
    ];

    for (mutation, subject, sensitivity, exportability, note, expected) in requests {
        let mut values = vec![
            ("memory_id", JsonValue::String(MEMORY.to_owned())),
            ("mutation", JsonValue::String(mutation.to_owned())),
        ];
        if let Some(subject) = subject { values.push(("subject", JsonValue::String(subject.to_owned()))); }
        if let Some(sensitivity) = sensitivity { values.push(("sensitivity", JsonValue::String(sensitivity.to_owned()))); }
        if let Some(exportability) = exportability { values.push(("exportability", JsonValue::String(exportability.to_owned()))); }
        if let Some(note) = note { values.push(("note", JsonValue::String(note.to_owned()))); }
        let request = V2UpdateMemoryRequest::decode(&arguments(values)).unwrap();
        assert_eq!(request.mutation, expected);
        service.update(request).unwrap();
    }

    assert_eq!(
        *updates.lock().unwrap(),
        vec![
            (V2UpdateMutation::Confirm, None),
            (V2UpdateMutation::Reject, None),
            (V2UpdateMutation::Contest, Some("audit note".to_owned())),
            (V2UpdateMutation::Resolve, None),
            (V2UpdateMutation::Supersede, None),
            (V2UpdateMutation::Revive, None),
            (V2UpdateMutation::Accept, None),
            (V2UpdateMutation::SetSubject("Typed subject".to_owned()), None),
            (V2UpdateMutation::SetSubject("x".repeat(120)), None),
            (V2UpdateMutation::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Restricted), None),
            (V2UpdateMutation::CorrectExportability(locus_kit::adjectives::AdjectiveExportability::Public), None),
        ]
    );
}

#[test]
fn inapplicable_or_missing_update_payloads_are_rejected_before_lower() {
    let lower = Lower::default();
    let calls = Arc::clone(&lower.calls);
    let _service = V2MemoryMutationService::new(Authority::default(), lower);
    for value in [
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String(" confirm ".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("subject", JsonValue::String("inapplicable".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("sensitivity", JsonValue::String("normal".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("exportability", JsonValue::String("private".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("note", JsonValue::String("ignored".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("set_subject".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("set_subject".to_owned())), ("subject", JsonValue::String("x".repeat(121)))]),
        // 121 grapheme clusters (242 scalars): over the cluster limit, rejected.
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("set_subject".to_owned())), ("subject", JsonValue::String("e\u{301}".repeat(121)))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("correct_sensitivity".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("correct_exportability".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("set_sensitivity".to_owned())), ("sensitivity", JsonValue::String("normal".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("content", JsonValue::String("unsupported".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("location", JsonValue::String("unsupported".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("wing", JsonValue::String("unsupported".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("confirm".to_owned())), ("event_time", JsonValue::String("2026-09-08T00:00:00Z".to_owned()))]),
    ] {
        assert!(V2UpdateMemoryRequest::decode(&value).is_err());
    }
    assert!(calls.lock().unwrap().is_empty(), "invalid update payload reached lower mutate");
}

#[test]
fn requests_match_the_frozen_operation_keys_and_reject_unknowns() {
    let update = V2UpdateMemoryRequest::decode(&arguments([
        ("memory_id", JsonValue::String(MEMORY.to_owned())), ("mutation", JsonValue::String("set_subject".to_owned())),
        ("subject", JsonValue::String("A compact subject".to_owned())),
    ])).unwrap();
    assert_eq!(update.memory_id, uuid(MEMORY));

    let link = V2LinkMemoriesRequest::decode(&arguments([
        ("from_id", JsonValue::String(MEMORY.to_owned())), ("to_id", JsonValue::String(TUNNEL.to_owned())),
        ("relationship", JsonValue::String("contradicts".to_owned())), ("confidence", JsonValue::String("high".to_owned())),
    ])).unwrap();
    assert_eq!(link.relationship, "contradicts");

    let unknown = V2ReviewTunnelRequest::decode(&arguments([
        ("tunnel_id", JsonValue::String(TUNNEL.to_owned())), ("decision", JsonValue::String("accept".to_owned())),
        ("reviewed_by", JsonValue::String("must-not-cross-v1".to_owned())),
    ])).unwrap_err();
    assert_eq!(unknown.path, "$.reviewed_by");
}

