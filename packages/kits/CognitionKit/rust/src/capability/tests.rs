// codechi:test zit
//! Fixtures for the capability set and the gate.
use super::*;
use crate::error::RecipeError;

#[test]
fn all_shipped_capabilities_available_by_default() {
    assert!(verify_capabilities(&NeuronKitCapability::ALL, &shipped_capabilities()).is_ok());
    assert_eq!(shipped_capabilities(), NeuronKitCapability::ALL.to_vec());
}

#[test]
fn empty_requirement_always_passes() {
    assert!(verify_capabilities(&[], &shipped_capabilities()).is_ok());
    assert!(verify_capabilities(&[], &[]).is_ok());
}

#[test]
fn missing_capability_throws_naming_it() {
    // Host supports only hybridRecall; a recipe needing runTournament
    // must fail naming runTournament.
    let available = [NeuronKitCapability::HybridRecall];
    let required = [
        NeuronKitCapability::HybridRecall,
        NeuronKitCapability::RunTournament,
    ];
    assert_eq!(
        verify_capabilities(&required, &available),
        Err(RecipeError::MissingCapability(
            NeuronKitCapability::RunTournament
        ))
    );
}

#[test]
fn first_missing_reported_in_declaration_order() {
    // With benchmark AND deriveBranch both missing, deriveBranch is
    // reported because it precedes benchmark in ALL order.
    let available = [
        NeuronKitCapability::HybridRecall,
        NeuronKitCapability::Synthesize,
    ];
    let required = [
        NeuronKitCapability::Benchmark,
        NeuronKitCapability::DeriveBranch,
    ];
    assert_eq!(
        verify_capabilities(&required, &available),
        Err(RecipeError::MissingCapability(
            NeuronKitCapability::DeriveBranch
        ))
    );
}

#[test]
fn raw_values_match_swift() {
    let pairs = [
        (NeuronKitCapability::HybridRecall, "hybridRecall"),
        (NeuronKitCapability::Synthesize, "synthesize"),
        (NeuronKitCapability::DeriveBranch, "deriveBranch"),
        (NeuronKitCapability::PromoteBranch, "promoteBranch"),
        (NeuronKitCapability::Benchmark, "benchmark"),
        (NeuronKitCapability::RunTournament, "runTournament"),
        (
            NeuronKitCapability::AssociationRuleMining,
            "associationRuleMining",
        ),
        (
            NeuronKitCapability::FormalConceptAnalysis,
            "formalConceptAnalysis",
        ),
        (NeuronKitCapability::ExploratoryRecall, "exploratoryRecall"),
    ];
    for (cap, raw) in pairs {
        assert_eq!(cap.raw_value(), raw);
    }
}

#[test]
fn new_capabilities_appear_in_all_and_shipped() {
    // AR, FCA, and ExploratoryRecall cases are in declaration order
    // after runTournament, present in ALL, and covered by
    // shipped_capabilities().
    assert!(NeuronKitCapability::ALL.contains(&NeuronKitCapability::AssociationRuleMining));
    assert!(NeuronKitCapability::ALL.contains(&NeuronKitCapability::FormalConceptAnalysis));
    assert!(NeuronKitCapability::ALL.contains(&NeuronKitCapability::ExploratoryRecall));
    assert!(shipped_capabilities().contains(&NeuronKitCapability::AssociationRuleMining));
    assert!(shipped_capabilities().contains(&NeuronKitCapability::FormalConceptAnalysis));
    assert!(shipped_capabilities().contains(&NeuronKitCapability::ExploratoryRecall));
    assert_eq!(NeuronKitCapability::ALL.len(), 9);
}
