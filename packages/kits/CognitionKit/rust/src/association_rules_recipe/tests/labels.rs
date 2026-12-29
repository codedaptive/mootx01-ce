// codechi:test rit
// AssociationRules labels: canonical label names, and the 64-label cap.
use crate::association_rules_recipe::run_association_rules;
use crate::association_rules_recipe::support::{
    NOW,
    capture_drawer,
    coord_with_estate,
    unconfirmed,
    zero_thresholds,
};
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};

// CK-AR-3: canonical labels use lowercase camelCase names.
#[test]
fn labels_use_canonical_swift_names() {
    let (coord, h) = coord_with_estate();
    capture_drawer(
        &coord,
        &h,
        "study",
        ContentKind::Prose,
        CaptureChannel::ImportedFile,
    );
    let out = run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    // All antecedent/consequent strings use the canonical vocabulary.
    let all_labels: Vec<&str> = out
        .rules
        .iter()
        .flat_map(|r| [r.antecedent.as_str(), r.consequent.as_str()])
        .collect();
    // "importedFile" (camelCase), not "ImportedFile" (Rust Debug name).
    for label in all_labels {
        if label.starts_with("channel:") {
            assert!(
                !label.contains("ImportedFile"),
                "must use Swift camelCase: {label}"
            );
            assert!(
                label.contains("importedFile"),
                "must use Swift camelCase: {label}"
            );
        }
        if label.starts_with("kind:") {
            // "prose" not "Prose"
            assert!(
                !label
                    .chars()
                    .nth(5)
                    .map(|c| c.is_uppercase())
                    .unwrap_or(false),
                "kind label must be lowercase: {label}"
            );
        }
    }
}

// CK-AR-OV: more than 64 distinct labels trips the documented cap.
// 62 unique rooms + the three shared kind/channel/sensitivity labels
// make 65 labels, over the 64-label table. The Swift twin scripts drawers
// in the same 62 rooms, the smallest count that crosses the cap.
// The recipe flags overflow AND still mines rules over the kept labels;
// channel:/kind: precede room:* and co-occur in every drawer.
#[test]
fn label_overflow_is_flagged_and_rules_still_mine() {
    let (coord, h) = coord_with_estate();
    for i in 0..62 {
        capture_drawer(
            &coord,
            &h,
            &format!("room{i:02}"),
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
    }

    // Explicit limit bypasses the coordinator.recall default-50 cap so
    // the overflow code path (>64 labels) is reachable.
    let mut large_frame = unconfirmed();
    large_frame.limit = Some(100);
    let out = run_association_rules(&coord, &h, large_frame, zero_thresholds(), NOW).unwrap();

    assert!(
        out.label_overflow,
        "more than 64 distinct labels flags the cap"
    );
    assert_eq!(out.drawer_count, 62);
    assert!(
        !out.rules.is_empty(),
        "rules still mine over the kept (sorted-first-64) labels"
    );
}
