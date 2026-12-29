// RecipeCatalog.swift
//
// An enumerable catalog of the behaviour recipes CognitionKit ships. A
// recipe's `Input` and `Output` are associated types, so recipes cannot share
// a homogeneous array, but their metadata can. `RecipeDescriptor`
// (RecipeDescriptor.swift) is the type-erased metadata (name, version,
// description, required capabilities). `RecipeCatalog` is the registry of all
// shipped recipes.
//
// Any caller can ask what recipes exist and what each one needs, without
// hard-coding the list. A new recipe registers here once.

import Foundation

/// The registry of behaviour recipes CognitionKit ships. The single
/// place a new recipe is registered for discovery; both the ARIA_MCP
/// tool surface and any in-process enumerator read from here.
public enum RecipeCatalog {

    /// Every catalog descriptor, in stable declaration order: the foundational
    /// recipes first, then the reasoning lenses by category. An entry is either
    /// built from a `Recipe` value or declared as literal metadata. Some
    /// literal entries have no `Recipe` conformer in this module. Descriptor
    /// strings are held to catalog parity (SPEC I-5).
    public static let all: [RecipeDescriptor] = [
        RecipeDescriptor(GroundedSynthesis()),
        RecipeDescriptor(MigrationBenchmark()),
        // Structure lenses.
        RecipeDescriptor(
            name: "keystones", version: "1.0.0",
            description: "Reasoning lens: rank a wing's load-bearing memories by centrality over its drawer-to-drawer tunnel graph.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "constellation", version: "1.0.0",
            description: "Reasoning lens: recover the emergent communities of a wing's drawer-to-drawer tunnel graph.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "free_association", version: "1.0.0",
            description: "Reasoning lens: from a seed memory, walk the wing's tunnel graph with restart and rank the memories the walk keeps landing on.",
            requiredCapabilities: []),
        // Topic lenses.
        RecipeDescriptor(
            name: "theme_weather", version: "1.0.0",
            description: "Reasoning lens: per-room momentum — recent attention share vs historical share; what's rising and what's fading.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "latent_themes", version: "1.0.0",
            description: "Reasoning lens: factor the recalled set's metadata co-occurrence into soft latent themes — the emergent topics in how the estate is filed.",
            requiredCapabilities: []),
        // Preference lens.
        RecipeDescriptor(
            name: "bias", version: "1.0.0",
            description: "Reasoning lens: representation bias vs a reference, per-room dismissal rates, and learned preference from real curation choices.",
            requiredCapabilities: []),
        // Surprise lenses.
        RecipeDescriptor(
            name: "drift", version: "1.0.0",
            description: "Reasoning lens: how far the room distribution after a split instant has drifted from the distribution before it.",
            requiredCapabilities: []),
        // Diffusion node layer: a single memory's motion over time.
        RecipeDescriptor(
            name: "node_motion", version: "1.0.0",
            description: "Reasoning lens (diffusion, node layer): how a single memory has MOVED over time — its mutation volatility (decay-weighted recent-churn mass), its topic trajectory (the UDC anchors it has occupied), whether it reanchored, and a write-time anomaly verdict (churning / reanchored / stable). Reads the memory's fresh audit history.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "cohesion", version: "1.0.0",
            description: "Reasoning lens: flag the recalled memories whose content cohesion with their peers is anomalously low — the odd-ones-out.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "lens_contradiction", version: "1.0.0",
            description: "Reasoning lens: surface genuine contradictions — drawer pairs linked by a `contradicts` tunnel and KG facts with conflicting objects for the same subject+predicate key.",
            requiredCapabilities: []),
        // Grounding / trust lens.
        RecipeDescriptor(
            name: "trust_grounded_synthesis", version: "1.1.0",
            description: "Reasoning lens: recall, rank by provenance trust (canonical and user above derived), and synthesize the trust-ordered set.",
            requiredCapabilities: [.synthesize]),
        // Associative lens.
        RecipeDescriptor(
            name: "partial_cue_recall", version: "1.0.0",
            description: "Reasoning lens: one anchor memory, three recalls — feels-like, about-this, from-then — by per-block fingerprint matching.",
            requiredCapabilities: []),
        // Prediction lenses.
        RecipeDescriptor(
            name: "anticipate", version: "1.0.0",
            description: "Reasoning lens: learn which capture actions tend to reach a target outcome, ranked by conservative success rate.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "tunnel_successor", version: "1.0.0",
            description: "Reasoning lens: the memories an anchor points onward to by explicit tunnels, ranked by frequency.",
            requiredCapabilities: []),
        // Federated lenses.
        RecipeDescriptor(
            name: "mind_overlap", version: "1.0.0",
            description: "Reasoning lens (federated): privacy-preserving overlap of two estates via differentially-private fingerprint summaries.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "estate_divergence", version: "1.0.0",
            description: "Reasoning lens (federated): how two estates' room distributions diverge, by Jensen-Shannon divergence.",
            requiredCapabilities: []),
        // Analytics lenses.
        RecipeDescriptor(AssociationRules()),
        RecipeDescriptor(FormalConcepts()),
        RecipeDescriptor(AprioriRules()),
        // Temporal lenses (Lenses 1–3, Time+Prediction).
        RecipeDescriptor(
            name: "moment", version: "1.0.0",
            description: "Reasoning lens: OR-reduce the primary window's fingerprints into a temporal signature and rank comparison windows by Hamming proximity.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "rhythm", version: "1.0.0",
            description: "Reasoning lens: FFT over a time-bucketed fingerprint bit series to surface the dominant periodic activity patterns.",
            requiredCapabilities: []),
        RecipeDescriptor(
            name: "precedence", version: "1.0.0",
            description: "Reasoning lens: fold the estate's audit trail into T-matrix deltas and rank the antecedents most predictive of a target field-value coordinate.",
            requiredCapabilities: []),
        // Information-theoretic lens (Lens 4, Topics).
        RecipeDescriptor(
            name: "complexity", version: "1.0.0",
            description: "Reasoning lens: Shannon entropy (and optional mutual information) over the distribution of a label field across the recalled set.",
            requiredCapabilities: []),
        // Steerable-fusion recipe: one parameterized recipe over the named
        // RecallShape presets.
        RecipeDescriptor(ShapedRecall()),
        // Exploratory-recall recipe: random walk with restart from a seed drawer
        // over a wing's tunnel graph (GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4). Consumes
        // SubstrateML.RandomWalks.walkWithRestart.
        RecipeDescriptor(ExploratoryRecall()),
        // Distilled-recall recipe: exact-search geometry with inline distilled-representation
        // hydration — the ContextDistillLib converter runs at read time, so every row
        // renders without a sweep dependency.
        RecipeDescriptor(DistilledRecall()),
        // Escalation-ladder recall: runs cheap-first stages and stops at the
        // first confident result. Stage 1 is the session_hybrid preset. Stage 2
        // is PreciseRecall with hamming+text. There is no federation stage.
        RecipeDescriptor(
            name: "walk_recall",
            version: "1.0.0",
            description: "Escalation-ladder recall: run a cheap session_hybrid stage first and stop when the top-gap is confident (≥ 0.25); escalate to a precise hamming+text re-rank only when Stage 1 is insufficient. Faster than precise recall for the common case; falls back gracefully when the estate needs the extra precision.",
            requiredCapabilities: []),
        // Composed-recall executor: gather, sequence, select, and return slots
        // filled by the caller's configuration. Sequences GLK verbs only.
        RecipeDescriptor(ComposedRecall()),
    ]
}
