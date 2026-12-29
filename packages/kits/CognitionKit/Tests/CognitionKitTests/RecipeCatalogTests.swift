// RecipeCatalogTests.swift
//
// The catalog is the "broader reach" primitive: it must enumerate every
// shipped recipe and each descriptor must match the recipe's own
// metadata, so any enumerator (MCP surface, agent, composing recipe)
// sees the truth.
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
@testable import CognitionKit

@Suite("RecipeCatalogTests")
struct RecipeCatalogTests {

    @Test("catalog lists all shipped recipes")
    func catalogListsAllShippedRecipes() {
        // Every catalog descriptor registers (LENS_DISCOVERABILITY_DECISION v2.0):
        // the 2 foundational recipes plus the 16 reasoning lenses plus the 3
        // analytics lenses plus the 4 temporal/entropy lenses plus shaped_recall,
        // recall_exploratory, distilled_recall, and the walk_recall
        // escalation-ladder recipe (D10), and the recall_composed executor
        // = 30 total.
        #expect(RecipeCatalog.names.sorted() == [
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
        ])
    }

    @Test("lens descriptors carry their capability gates")
    func lensDescriptorsCarryCapabilityGates() throws {
        // trust_grounded_synthesis sequences NeuronKit synthesize and
        // declares it; the other lenses sequence no declared capability
        // and register with an empty set.
        let trust = try #require(RecipeCatalog.descriptor(named: "trust_grounded_synthesis"))
        #expect(trust.requiredCapabilities == [.synthesize])
        let keystones = try #require(RecipeCatalog.descriptor(named: "keystones"))
        #expect(keystones.requiredCapabilities.isEmpty)
        // Analytics lenses carry their respective capability requirements.
        let ar = try #require(RecipeCatalog.descriptor(named: "association_rules"))
        #expect(ar.requiredCapabilities == [.associationRuleMining])
        let fca = try #require(RecipeCatalog.descriptor(named: "formal_concepts"))
        #expect(fca.requiredCapabilities == [.formalConceptAnalysis])
        // Exploratory-recall recipe gates on exploratoryRecall (RandomWalks.walkWithRestart).
        let er = try #require(RecipeCatalog.descriptor(named: "recall_exploratory"))
        #expect(er.requiredCapabilities == [.exploratoryRecall])
    }

    @Test("descriptor matches live recipe metadata")
    func descriptorMatchesLiveRecipeMetadata() throws {
        // The descriptor projection must equal what the live recipe
        // reports — no drift between the catalog and the recipe.
        let gs = GroundedSynthesis()
        let descriptor = try #require(RecipeCatalog.descriptor(named: gs.name))
        #expect(descriptor.version == gs.version)
        #expect(descriptor.description == gs.description)
        #expect(descriptor.requiredCapabilities == gs.requiredCapabilities)
    }

    @Test("descriptor projection from recipe")
    func descriptorProjectionFromRecipe() {
        let mb = MigrationBenchmark()
        let descriptor = RecipeDescriptor(mb)
        #expect(descriptor.name == "migration_benchmark")
        #expect(descriptor.requiredCapabilities == [.deriveBranch, .benchmark, .promoteBranch])
    }

    @Test("catalog names match recipe_catalog.rs declaration order — 30 entries")
    func catalogNamesMatchRustDeclarationOrder() {
        // Literal ordered list mirroring `recipe_catalog()` in
        // rust/src/catalog/recipe_catalog.rs.
        // All 30 entries are registered in both Swift and Rust. Any reordering
        // on either side, or a Swift recipe absent from this list, breaks this
        // test — that is its purpose.
        #expect(RecipeCatalog.names == [
            "grounded_synthesis",
            "migration_benchmark",
            "keystones",
            "constellation",
            "free_association",
            "theme_weather",
            "latent_themes",
            "bias",
            "drift",
            "node_motion",
            "cohesion",
            "lens_contradiction",
            "trust_grounded_synthesis",
            "partial_cue_recall",
            "anticipate",
            "tunnel_successor",
            "mind_overlap",
            "estate_divergence",
            "association_rules",
            "formal_concepts",
            "apriori_rules",
            "moment",
            "rhythm",
            "precedence",
            "complexity",
            "shaped_recall",
            "recall_exploratory",
            "distilled_recall",
            "walk_recall",
            "recall_composed",
        ])
    }

    @Test("recall_composed descriptor matches recipe_catalog.rs byte-for-byte")
    func recallComposedDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust recall_composed descriptor
        // in rust/src/catalog/recipe_catalog.rs (twin test
        // `recall_composed_descriptor_matches_swift` in catalog/tests.rs).
        let d = try #require(RecipeCatalog.descriptor(named: "recall_composed"))
        let recipe = ComposedRecall()
        #expect(d == RecipeDescriptor(recipe))
        #expect(d.version == "1.0.0")
        #expect(d.description == "Composed recall: gather memory sets (recall doors, tunnel chain walks), bound them by the filter, order and split them into units, score each unit per signal, keep units by threshold, apply explicit revisions, pick latest, trace or change, and return the picked units' bodies within a per-unit budget.")
        #expect(d.requiredCapabilities.isEmpty)
    }

    @Test("association_rules descriptor matches recipe_catalog.rs byte-for-byte")
    func associationRulesDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust association_rules descriptor
        // in rust/src/catalog/recipe_catalog.rs. The Rust test
        // `association_rules_descriptor_matches_swift` (catalog/tests.rs) mirrors this test — both must stay in sync.
        let d = try #require(RecipeCatalog.descriptor(named: "association_rules"))
        #expect(d.version == "1.0.0")
        #expect(d.description ==
            "Recall a frame, project each drawer's categorical facets into a co-occurrence matrix, and mine pairwise association rules.")
        #expect(d.requiredCapabilities == [.associationRuleMining])
    }

    @Test("apriori_rules descriptor matches recipe_catalog.rs byte-for-byte")
    func aprioriRulesDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust apriori_rules descriptor
        // in rust/src/catalog/recipe_catalog.rs. The Rust test
        // `apriori_rules_descriptor_matches_swift` (catalog/tests.rs) mirrors this test — both must stay in sync.
        let d = try #require(RecipeCatalog.descriptor(named: "apriori_rules"))
        #expect(d.version == "1.0.0")
        #expect(d.description ==
            "Read the estate's audit log and mine multi-antecedent association rules via the Apriori algorithm.")
        #expect(d.requiredCapabilities == [.associationRuleMining])
    }

    @Test("recall_exploratory descriptor matches recipe_catalog.rs byte-for-byte")
    func recallExploratoryDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust recall_exploratory descriptor
        // in rust/src/catalog/recipe_catalog.rs. The Rust test
        // `recall_exploratory_descriptor_matches_swift` (catalog/tests.rs) mirrors this test — both must stay in sync.
        let d = try #require(RecipeCatalog.descriptor(named: "recall_exploratory"))
        #expect(d.version == "1.0.0")
        #expect(d.description ==
            "Walk with restart from a seed drawer over a wing's tunnel graph and return the most-visited drawers ranked by visit frequency.")
        #expect(d.requiredCapabilities == [.exploratoryRecall])
    }

    @Test("formal_concepts descriptor matches recipe_catalog.rs byte-for-byte")
    func formalConceptsDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust formal_concepts descriptor
        // in rust/src/catalog/recipe_catalog.rs. The Rust test
        // `formal_concepts_descriptor_matches_swift` (catalog/tests.rs) mirrors this test — both must stay in sync.
        let d = try #require(RecipeCatalog.descriptor(named: "formal_concepts"))
        #expect(d.version == "1.0.0")
        #expect(d.description ==
            "Recall a frame, build a formal context whose attributes are each drawer's trust, lattice anchors, sensitivity, and filing facets, mine bounded formal concepts — emergent provenance and about-ness clusters — derive cover deltas (structural lens over the concept order) over the mined concept set, and compute the bounded Duquenne–Guigues canonical basis of sound logical implications.")
        #expect(d.requiredCapabilities == [.formalConceptAnalysis])
    }

    @Test("distilled_recall descriptor matches recipe_catalog.rs byte-for-byte")
    func distilledRecallDescriptorMatchesCatalogRS() throws {
        // Byte-for-byte parity anchor with the Rust distilled_recall descriptor
        // in rust/src/catalog/recipe_catalog.rs. The Rust test
        // `distilled_recall_descriptor_matches_swift` (catalog/tests.rs) mirrors this test — both must stay in sync.
        let d = try #require(RecipeCatalog.descriptor(named: "distilled_recall"))
        #expect(d.version == "2.0.0")
        #expect(d.description ==
            "Distilled recall: exact-search geometry over originals with the whole-document compression — identical ranking to exact search, smaller payloads, per-hit token counts.")
        #expect(d.requiredCapabilities.isEmpty)
    }

    @Test("unknown name yields nil descriptor")
    func unknownNameYieldsNilDescriptor() {
        #expect(RecipeCatalog.descriptor(named: "no_such_recipe") == nil)
    }

    @Test("descriptor round-trips through Codable")
    func descriptorRoundTripsThroughCodable() throws {
        let original = RecipeDescriptor(GroundedSynthesis())
        let data = try JSONEncoder().encode(original)
        let decoded = try JSONDecoder().decode(RecipeDescriptor.self, from: data)
        #expect(decoded == original)
    }
}
