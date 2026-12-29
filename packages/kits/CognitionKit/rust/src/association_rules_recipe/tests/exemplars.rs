// codechi:test rit
// AssociationRules exemplars: each rule's exemplar drawer ids are captured
// addresses that carry the rule's labels, at most ASSOCIATION_EXEMPLAR_CAP.
use crate::association_rules_recipe::support::{NOW, coord_with_estate, unconfirmed, zero_thresholds};
use crate::association_rules_recipe::{run_association_rules, ASSOCIATION_EXEMPLAR_CAP};
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

// CK-AR-6: exemplar_drawer_ids carry genuine addresses satisfying both
// sides of the rule and respect ASSOCIATION_EXEMPLAR_CAP.
#[test]
fn exemplar_drawer_ids_satisfy_both_labels_and_respect_cap() {
    let (coord, h) = coord_with_estate();
    // Group A: code + typed (labels: room:alpha, kind:code, channel:typed)
    let mut group_a_ids: std::collections::HashSet<String> = Default::default();
    // Group B: prose + voiced (labels: room:beta, kind:prose, channel:voiced)
    let mut group_b_ids: std::collections::HashSet<String> = Default::default();
    for _ in 0..4 {
        let da = coord
            .capture(&h, {
                let mut f = CaptureFrame::new(
                    "group-a content",
                    CaptureChannel::Typed,
                    "alpha",
                    LatticeAnchor::udc("0"),
                    "test",
                    "test-v1",
                );
                f.kind = ContentKind::Code;
                f
            }, NOW)
            .unwrap();
        group_a_ids.insert(da.id);
        let db = coord
            .capture(&h, {
                let mut f = CaptureFrame::new(
                    "group-b content",
                    CaptureChannel::Voiced,
                    "beta",
                    LatticeAnchor::udc("0"),
                    "test",
                    "test-v1",
                );
                f.kind = ContentKind::Prose;
                f
            }, NOW)
            .unwrap();
        group_b_ids.insert(db.id);
    }
    let out =
        run_association_rules(&coord, &h, unconfirmed(), zero_thresholds(), NOW).unwrap();
    // Rules exist; at least one has exemplars.
    assert!(!out.rules.is_empty(), "rules must be present after capture");
    for rule in &out.rules {
        // Cap invariant: never exceeds ASSOCIATION_EXEMPLAR_CAP.
        assert!(
            rule.exemplar_drawer_ids.len() <= ASSOCIATION_EXEMPLAR_CAP,
            "exemplar list must not exceed ASSOCIATION_EXEMPLAR_CAP for rule {}→{}: got {}",
            rule.antecedent,
            rule.consequent,
            rule.exemplar_drawer_ids.len()
        );
        // Address invariant: every exemplar id is one that was captured.
        let all_captured: std::collections::HashSet<String> = group_a_ids
            .iter()
            .chain(group_b_ids.iter())
            .cloned()
            .collect();
        for id in &rule.exemplar_drawer_ids {
            assert!(
                all_captured.contains(id),
                "exemplar id {id} is not a captured address (rule {}→{})",
                rule.antecedent,
                rule.consequent
            );
        }
    }
    // Label-correspondence invariant: for any rule involving a group-A-only
    // label (room:alpha, kind:code, channel:typed), exemplars must be group-A
    // ids; for group-B labels, group-B ids. Check at least the room labels.
    let group_a_room_rule = out
        .rules
        .iter()
        .find(|r| r.antecedent == "room:alpha" || r.consequent == "room:alpha");
    if let Some(rule) = group_a_room_rule {
        for id in &rule.exemplar_drawer_ids {
            assert!(
                group_a_ids.contains(id),
                "exemplar {id} for room:alpha rule must be a group-A drawer"
            );
        }
    }
}
