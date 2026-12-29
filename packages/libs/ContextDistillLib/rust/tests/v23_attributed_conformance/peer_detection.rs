// codechi:test zit
//! Peer-dialogue detection: the strict topology thresholds, fences and document exchange.

use super::support::{distill, mode};

use context_distill_lib::converter::ContextDistillConverter;

#[test]
fn v23_requires_every_strict_topology_threshold() {
    let cases = [
        // Fewer than six tagged turns.
        ["Alice: 1", "Bob: 2", "Alice: 3", "Bob: 4", "Alice: 5"].join("\n"),
        // More than two distinct labels.
        [
            "Alice: 1", "Bob: 2", "Carol: 3", "Alice: 4", "Bob: 5", "Carol: 6",
        ]
        .join("\n"),
        // Eight of nine nonblank lines are tagged: 88%, below the 90% floor.
        [
            "Alice: 1", "Bob: 2", "Alice: 3", "Bob: 4", "untagged", "Alice: 5", "Bob: 6",
            "Alice: 7", "Bob: 8",
        ]
        .join("\n"),
        // Two labels, but only one switch among five adjacencies.
        [
            "Alice: 1", "Alice: 2", "Alice: 3", "Bob: 4", "Bob: 5", "Bob: 6",
        ]
        .join("\n"),
        // Pinned roles are never arbitrary peers.
        [
            "User: 1", "Alice: 2", "User: 3", "Alice: 4", "User: 5", "Alice: 6",
        ]
        .join("\n"),
        // Metadata labels are never arbitrary peers.
        [
            "Name: Alice",
            "Date: 1",
            "Name: Bob",
            "Date: 2",
            "Name: Carol",
            "Date: 3",
        ]
        .join("\n"),
    ];

    for source in cases {
        let result = distill(&source, ContextDistillConverter::IntentSpanV23Attributed);
        assert_ne!(
            mode(&result),
            "peer-dialogue",
            "false positive for:\n{source}"
        );
        assert_eq!(result.selection_details["rendering"], "source-exact");
        assert!(!result.compact_core.contains(" said: "));
    }
}

#[test]
fn v23_detector_is_fence_aware() {
    let outside_peers = [
        "Alice: one",
        "Bob: two",
        "Alice: three",
        "Bob: four",
        "Alice: five",
        "Bob: six",
        "```",
        "Carol: fenced example",
        "Date: 2026-09-02",
        "```",
    ]
    .join("\n");
    assert_eq!(
        mode(&distill(
            &outside_peers,
            ContextDistillConverter::IntentSpanV23Attributed,
        )),
        "peer-dialogue"
    );

    let fenced_only = [
        "```",
        "Alice: one",
        "Bob: two",
        "Alice: three",
        "Bob: four",
        "Alice: five",
        "Bob: six",
        "```",
        "ordinary prose",
    ]
    .join("\n");
    assert_ne!(
        mode(&distill(
            &fenced_only,
            ContextDistillConverter::IntentSpanV23Attributed,
        )),
        "peer-dialogue"
    );
}

#[test]
fn document_exchange_precedes_peer_detection() {
    let payload = [
        "Alice: source fact one. ",
        "Bob: source fact two. ",
        "Alice: source fact three. ",
        "Bob: source fact four. ",
        "Alice: source fact five. ",
        "Bob: source fact six. ",
    ]
    .join("")
    .repeat(8);
    let source = format!(
        "User: Review this supplied document.\n{payload}\nAssistant: The generated transform is omitted."
    );
    let result = distill(&source, ContextDistillConverter::IntentSpanV23Attributed);
    assert_eq!(mode(&result), "document-exchange");
    assert_eq!(result.selection_details["rendering"], "source-exact");
}
