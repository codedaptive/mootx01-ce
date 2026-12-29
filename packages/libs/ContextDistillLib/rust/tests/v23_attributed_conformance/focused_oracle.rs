// codechi:test zit
//! The focused Python oracle case for peer-dialogue attributed prose.

use super::support::mode;

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::converter::ContextDistillConverter;
use context_distill_lib::distiller::ContextDistiller;
use context_distill_lib::input::DistillationInput;
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn v23_attributed_matches_focused_python_oracle() {
    let source = [
        "Alice: Good morning!",
        "Bob: Hi there!",
        "Alice: I decided to move to Boston on 2026-09-02.",
        "Bob: That sounds exciting and wonderful.",
        "Alice: I will start the new job on Friday.",
        "Bob: I prefer Austin, but Boston has great museums.",
        "Alice: The move requires 12 boxes.",
        "Bob: I can help pack the 12 boxes.",
    ]
    .join("\n");
    let trailer = "(*[ place: Boston, quantity: 12 ]*)";
    let result = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64)).distill(
        &DistillationInput::new(&source, trailer),
        ContextDistillConverter::IntentSpanV23Attributed,
    );

    assert_eq!(
        result.converter_id,
        "intent-span-v23-attributed@intent-span-v23.2-attributed-prose"
    );
    assert_eq!(result.ruleset_version, "intent-span-v23.2-attributed-prose");
    assert_eq!(mode(&result), "peer-dialogue");
    assert_eq!(
        result.selection_details["intent_span_version"],
        "intent-span-v22-authority-closure"
    );
    assert_eq!(
        result.selection_details["rendering"],
        "inline-attributed-prose"
    );
    assert_eq!(
        result.selection_details["peer_speakers"],
        serde_json::json!(["alice", "bob"])
    );
    assert_eq!(result.selection_details["peer_turn_count"], 8);
    assert_eq!(
        result.selection_details["discarded_turns"],
        serde_json::json!([
            {"reason": "filler", "speaker": "alice", "start": 0},
            {"reason": "filler", "speaker": "bob", "start": 21},
        ])
    );
    assert_eq!(
        result.compact_core,
        "Alice said: “I decided to move to Boston on 2026-09-02.” \
Bob said: “That sounds exciting and wonderful.” \
Alice said: “I will start the new job on Friday.” \
Bob said: “I prefer Austin, but Boston has great museums.” \
Alice said: “The move requires 12 boxes.” \
Bob said: “I can help pack the 12 boxes.”"
    );
    assert_eq!(result.applied_enrichment_trailer, trailer);
    assert_eq!(result.metrics["core_bytes"], 321);
    assert_eq!(result.metrics["distilled_bytes"], 357);
    assert_eq!(result.selection_details["selected_core_bytes"], 255);

    let spans = result.selected_source_spans.as_array().expect("spans");
    assert_eq!(spans.len(), 12);
    let selected_ids: HashSet<u64> = spans
        .iter()
        .filter_map(|span| span["atom_id"].as_u64())
        .collect();
    for span in spans {
        let start = span["start"].as_u64().expect("start") as usize;
        let end = span["end"].as_u64().expect("end") as usize;
        let start_byte = span["start_utf8_byte"].as_u64().expect("start byte") as usize;
        let end_byte = span["end_utf8_byte"].as_u64().expect("end byte") as usize;
        let source_chars: Vec<char> = source.chars().collect();
        assert_eq!(
            source_chars[start..end].iter().collect::<String>(),
            source[start_byte..end_byte]
        );
        if span["kind"] == "peer-speaker-prefix" {
            continue;
        }
        let prefix_dependencies: Vec<&Value> = span["dependencies"]
            .as_array()
            .expect("dependencies")
            .iter()
            .filter(|dependency| {
                let dependency_id = dependency.as_u64().expect("dependency id");
                selected_ids.contains(&dependency_id)
                    && spans.iter().any(|candidate| {
                        candidate["atom_id"].as_u64() == Some(dependency_id)
                            && candidate["kind"] == "peer-speaker-prefix"
                            && candidate["speaker"] == span["speaker"]
                    })
            })
            .collect();
        assert_eq!(prefix_dependencies.len(), 1);
    }
}
