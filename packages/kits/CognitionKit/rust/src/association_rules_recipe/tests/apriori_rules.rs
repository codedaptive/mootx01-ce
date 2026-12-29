// codechi:test rit
// AprioriRules recipe: an empty estate, GLK's mined rules surfaced unchanged,
// and its capability in the shipped set.
use crate::association_rules_recipe::run_apriori_rules;
use crate::association_rules_recipe::support::{
    capture_drawer,
    coord_with_estate,
    zero_apriori_thresholds,
};
use crate::capability::{shipped_capabilities, NeuronKitCapability};
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use substrate_ml::apriori_mining::AprioriThresholds;

// CK-AP-1: empty estate — no drawers, no Apriori rules. Runs the recipe past
// the capability gate and through the mine_apriori_rules wiring.
#[test]
fn apriori_empty_estate_yields_no_rules() {
    let (coord, h) = coord_with_estate();
    let out = run_apriori_rules(&coord, &h, zero_apriori_thresholds()).unwrap();
    assert!(
        out.rules.is_empty(),
        "fresh estate has no drawers and no Apriori rules"
    );
}

// CK-AP-3: the recipe surfaces a non-empty mined rule set unchanged and in
// order. Apriori mining is GeniusLocusKit's (`mine_apriori_rules` replays the
// audit log and runs SubstrateML's engine), so the recipe's own behaviour is
// to forward the caller's thresholds and return GLK's rules as they come.
// The Swift twin `aprioriRulesSurfacesMinedRulesUnchanged` scripts a
// GLK-shaped list through the read seam; this port has none, so the
// recipe is compared with GLK's own mining over the same live estate.
#[test]
fn apriori_rules_surfaces_mined_rules_unchanged() {
    let (coord, h) = coord_with_estate();
    for _ in 0..4 {
        capture_drawer(&coord, &h, "study", ContentKind::Prose, CaptureChannel::Typed);
        capture_drawer(&coord, &h, "work", ContentKind::Code, CaptureChannel::Voiced);
    }
    let thresholds = AprioriThresholds::new(0.1, 0.1, 0.5, 3);
    let mined = coord.mine_apriori_rules(&h, thresholds).unwrap();
    assert!(!mined.is_empty(), "premise: GLK mines at least one rule from these captures");

    let out = run_apriori_rules(&coord, &h, thresholds).unwrap();

    assert_eq!(out.rules, mined);
}

// CK-AP-2: AssociationRuleMining is in the shipped capability set. This
// checks set membership only; it does not call `run_apriori_rules` or
// observe estate-access ordering.
#[test]
fn apriori_capability_gate_is_association_rule_mining() {
    let caps = shipped_capabilities();
    assert!(
        caps.contains(&NeuronKitCapability::AssociationRuleMining),
        "shipped capabilities must include AssociationRuleMining for AprioriRules to run"
    );
}
