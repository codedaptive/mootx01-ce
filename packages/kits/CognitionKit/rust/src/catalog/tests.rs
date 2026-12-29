// codechi:test zit
//! Tests of the recipe catalog's descriptors.
//! Over 150 lines: tests only; the small-files rule starts a new test file past 300 lines.
use super::*;
use crate::capability::NeuronKitCapability;

#[test]
fn catalog_lists_all_shipped_recipes() {
    // All 30 entries: 2 foundational recipes, 16 reasoning lenses, 3
    // analytics lenses, 4 temporal and entropy lenses, and the shaped,
    // exploratory, distilled, walk, and composed recall recipes.
    let mut names = recipe_names();
    names.sort();
    assert_eq!(
        names,
        vec![
            "anticipate",
            "apriori_rules",
            "association_rules",
            "bias",
            "cohesion",
            "complexity",
            "constellation",
            "distilled_recall",
            "drift",
            "estate_divergence",
            "formal_concepts",
            "free_association",
            "grounded_synthesis",
            "keystones",
            "latent_themes",
            "lens_contradiction",
            "migration_benchmark",
            "mind_overlap",
            "moment",
            "node_motion",
            "partial_cue_recall",
            "precedence",
            "recall_composed",
            "recall_exploratory",
            "rhythm",
            "shaped_recall",
            "theme_weather",
            "trust_grounded_synthesis",
            "tunnel_successor",
            "walk_recall",
        ]
    );
}

#[test]
fn lens_descriptors_carry_capability_gates() {
    let trust = recipe_descriptor("trust_grounded_synthesis").unwrap();
    assert_eq!(
        trust.required_capabilities,
        vec![NeuronKitCapability::Synthesize]
    );
    let keystones = recipe_descriptor("keystones").unwrap();
    assert!(keystones.required_capabilities.is_empty());
    // Analytics lenses carry their capability requirements.
    let ar = recipe_descriptor("association_rules").unwrap();
    assert_eq!(
        ar.required_capabilities,
        vec![NeuronKitCapability::AssociationRuleMining]
    );
    let fca = recipe_descriptor("formal_concepts").unwrap();
    assert_eq!(
        fca.required_capabilities,
        vec![NeuronKitCapability::FormalConceptAnalysis]
    );
}

#[test]
fn migration_descriptor_capabilities_match_swift() {
    let d = recipe_descriptor("migration_benchmark").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(
        d.required_capabilities,
        vec![
            NeuronKitCapability::DeriveBranch,
            NeuronKitCapability::Benchmark,
            NeuronKitCapability::PromoteBranch,
        ]
    );
}

#[test]
fn grounded_descriptor_capabilities_match_swift() {
    let d = recipe_descriptor("grounded_synthesis").unwrap();
    assert_eq!(
        d.required_capabilities,
        vec![
            NeuronKitCapability::HybridRecall,
            NeuronKitCapability::Synthesize,
        ]
    );
}

#[test]
fn unknown_name_yields_none() {
    assert!(recipe_descriptor("no_such_recipe").is_none());
}

#[test]
fn descriptor_round_trips_through_serde() {
    let original = recipe_descriptor("grounded_synthesis").unwrap();
    let json = serde_json::to_string(&original).unwrap();
    let decoded: RecipeDescriptor = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, original);
    // The capability wire form uses the serde rename.
    assert!(json.contains("\"hybridRecall\""));
    assert!(json.contains("\"requiredCapabilities\""));
}

#[test]
fn association_rules_descriptor_matches_swift() {
    // Pins the descriptor text and capability wire form.
    let d = recipe_descriptor("association_rules").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(
        d.description,
        "Recall a frame, project each drawer's categorical facets into a co-occurrence matrix, and mine pairwise association rules."
    );
    assert_eq!(
        d.required_capabilities,
        vec![NeuronKitCapability::AssociationRuleMining]
    );
    // Wire form uses the serde rename.
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"associationRuleMining\""));
}

#[test]
fn formal_concepts_descriptor_matches_swift() {
    // Pins the descriptor text and capability wire form.
    let d = recipe_descriptor("formal_concepts").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(
        d.description,
        "Recall a frame, build a formal context whose attributes are each drawer's trust, lattice anchors, sensitivity, and filing facets, mine bounded formal concepts — emergent provenance and about-ness clusters — derive cover deltas (structural lens over the concept order) over the mined concept set, and compute the bounded Duquenne–Guigues canonical basis of sound logical implications."
    );
    assert_eq!(
        d.required_capabilities,
        vec![NeuronKitCapability::FormalConceptAnalysis]
    );
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"formalConceptAnalysis\""));
}

#[test]
fn apriori_rules_descriptor_matches_swift() {
    // Pins the descriptor text and capability wire form.
    let d = recipe_descriptor("apriori_rules").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(
        d.description,
        "Read the estate's audit log and mine multi-antecedent association rules via the Apriori algorithm."
    );
    assert_eq!(
        d.required_capabilities,
        vec![NeuronKitCapability::AssociationRuleMining]
    );
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"associationRuleMining\""));
}

#[test]
fn recall_exploratory_descriptor_matches_swift() {
    // Pins the descriptor text and capability wire form.
    let d = recipe_descriptor("recall_exploratory").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(
        d.description,
        "Walk with restart from a seed drawer over a wing's tunnel graph and return the most-visited drawers ranked by visit frequency."
    );
    assert_eq!(
        d.required_capabilities,
        vec![NeuronKitCapability::ExploratoryRecall]
    );
    // Wire form uses the serde rename.
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"exploratoryRecall\""));
}

#[test]
fn recall_composed_descriptor_matches_swift() {
    // Pins the descriptor text and its position at the end of the catalog.
    let d = recipe_descriptor("recall_composed").unwrap();
    assert_eq!(d.version, "1.0.0");
    assert_eq!(d.description, "Composed recall: gather memory sets (recall doors, tunnel chain walks), bound them by the filter, order and split them into units, score each unit per signal, keep units by threshold, apply explicit revisions, pick latest, trace or change, and return the picked units' bodies within a per-unit budget.");
    assert!(d.required_capabilities.is_empty());
    assert_eq!(recipe_names().last().map(String::as_str), Some("recall_composed"));
}

#[test]
fn distilled_recall_descriptor_matches_swift() {
    // Pins the descriptor text.
    let d = recipe_descriptor("distilled_recall").unwrap();
    assert_eq!(d.version, "2.0.0");
    assert_eq!(
        d.description,
        "Distilled recall: exact-search geometry over originals with the whole-document compression — identical ranking to exact search, smaller payloads, per-hit token counts."
    );
    assert!(d.required_capabilities.is_empty());
}
