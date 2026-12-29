// NeuronKitCapability.swift
//
// The set of NeuronKit reasoning capabilities a recipe may declare it
// depends on. Per COGNITIONKIT_SPEC § 4, `Recipe` protocol conformers declare
// the NeuronKit functions they will call in `requiredCapabilities`, and that
// declaration is verified BEFORE any execution begins — a recipe that
// cannot be fully executed fails immediately at the capability check
// (`RecipeError.missingCapability`), never mid-execution (spec B-5).
// Note: lens entry points that are static enums (Moment, Rhythm, Precedence,
// Complexity, etc.) do not declare `requiredCapabilities` or call
// `verifyCapabilities`; this pattern applies to `Recipe` conformers only.
//
// Each case names a shipped surface in the in-tree kits:
//   - hybridRecall          → HybridRecall.swift (NeuronKit free function)
//   - synthesize            → ContextSynthesizer.synthesize (NeuronKit enum static)
//   - deriveBranch          → BranchOps.swift (NeuronKit static)
//   - promoteBranch         → BranchOps.swift (NeuronKit static)
//   - benchmark             → BenchmarkAlgorithm.swift (NeuronKit static)
//   - runTournament         → Tournament.swift (NeuronKit static)
//   - associationRuleMining → AssociationRuleMining.swift (SubstrateML free function)
//   - formalConceptAnalysis → FormalConceptAnalysis.swift (SubstrateML BoundedConceptMiner)
//   - exploratoryRecall     → RandomWalks.walkWithRestart (SubstrateML; consumed by
//                             ExploratoryRecall.swift)
//
// The enum is a closed set of shipped capabilities. Names with no shipped
// function (elicitFraming, saveScenarioProfile) are absent, because a recipe
// cannot declare a dependency on a function that does not exist. That keeps
// the capability check a real gate.
//
// The lenses moment, rhythm, precedence, and complexity are pure math free
// functions with no SubstrateML gate and no branch or recall capability.
// Their catalog entries in RecipeCatalog.swift declare empty capability lists,
// and they have no enum cases. Each calls a NeuronKit free function on inputs
// the recipe pre-shapes, so the capability gate applies at the function level,
// not the recipe level.

import Foundation

/// A NeuronKit reasoning capability a recipe sequences. The host
/// declares which capabilities it supports; a recipe declares which it
/// needs; the check (`RecipeError.missingCapability`) runs before the
/// recipe executes (spec § 4, B-5 (§ 7)).
public enum NeuronKitCapability: String, Sendable, Hashable, CaseIterable, Codable {
    /// `NeuronKit.hybridRecall(_:handle:on:now:tuning:cueTerms:scoredLane:)` — RRF + MMR recall
    /// over the GLK recall verb, paged into a `RecallStream`.
    case hybridRecall

    /// `ContextSynthesizer.synthesize(from:estate:)` — read-only
    /// synthesis of a recall page into a `ContextDocument`.
    case synthesize

    /// `NeuronKit.deriveBranch(name:from:in:now:)` — derive a COW branch
    /// (thin forward over `GeniusLocusKit.glkDeriveBranch(name:from:now:)`).
    case deriveBranch

    /// `NeuronKit.promoteBranch(_:replacing:in:now:)` — promote a branch
    /// into its parent estate (thin forward over `glkPromoteBranch`).
    case promoteBranch

    /// `NeuronKit.benchmark(branch:against:queries:now:)` — recall-
    /// fidelity benchmark of a branch against an external corpus.
    case benchmark

    /// `NeuronKit.runTournament(branches:against:baseline:queries:evaluatedAt:interval:)`
    /// — benchmark + zero-silent-loss gate + survivor ranking.
    case runTournament

    /// `mineAssociationRules(matrix:activeRowCount:thresholds:)` — pairwise
    /// association-rule mining over the co-occurrence matrix O. A recipe
    /// builds a `MatrixO` from the recalled drawer set's field-value
    /// co-occurrence and delegates all rule-metric computation here.
    case associationRuleMining

    /// `BoundedConceptMiner.mine(context:)` — bounded formal concept analysis
    /// over a materialized `FormalContext`. A recipe builds the context from
    /// the recalled drawer set's field-value attributes (one row per drawer)
    /// and delegates all closure/dedup/ordering logic here.
    case formalConceptAnalysis

    /// `RandomWalks.walkWithRestart(seed:steps:restartProbability:rngSeed:adjacency:)`
    /// — estate-graph exploratory recall in RowId space, aggregating visits by
    /// row. Consumed by the `recall_exploratory` recipe
    /// (`ExploratoryRecall.swift`).
    case exploratoryRecall
}
