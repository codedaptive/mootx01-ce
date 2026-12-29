//! Over 150 lines: `recipe_catalog` is one `vec!` of descriptors, and splitting it would change the function.

use crate::capability::NeuronKitCapability;

use super::RecipeDescriptor;

/// Every shipped recipe's descriptor, in stable declaration order. This is
/// the single place a recipe is registered for discovery. The tests in
/// `catalog/tests.rs` assert these strings.
pub fn recipe_catalog() -> Vec<RecipeDescriptor> {
    vec![
        RecipeDescriptor {
            name: "grounded_synthesis".into(),
            version: "1.0.0".into(),
            description:
                "Hybrid-recall a query and synthesize the recalled drawers into a single grounded context document."
                    .into(),
            required_capabilities: vec![
                NeuronKitCapability::HybridRecall,
                NeuronKitCapability::Synthesize,
            ],
        },
        RecipeDescriptor {
            name: "migration_benchmark".into(),
            version: "1.0.0".into(),
            description:
                "Derive one branch per migration plan, benchmark each branch's recall fidelity against the origin (zero-silent-loss gate), and rank survivors."
                    .into(),
            required_capabilities: vec![
                NeuronKitCapability::DeriveBranch,
                NeuronKitCapability::Benchmark,
                NeuronKitCapability::PromoteBranch,
            ],
        },
        // Structure lenses.
        RecipeDescriptor {
            name: "keystones".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: rank a wing's load-bearing memories by centrality over its drawer-to-drawer tunnel graph."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "constellation".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: recover the emergent communities of a wing's drawer-to-drawer tunnel graph."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "free_association".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: from a seed memory, walk the wing's tunnel graph with restart and rank the memories the walk keeps landing on."
                    .into(),
            required_capabilities: vec![],
        },
        // Topic lenses.
        RecipeDescriptor {
            name: "theme_weather".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: per-room momentum — recent attention share vs historical share; what's rising and what's fading."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "latent_themes".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: factor the recalled set's metadata co-occurrence into soft latent themes — the emergent topics in how the estate is filed."
                    .into(),
            required_capabilities: vec![],
        },
        // Preference lens.
        RecipeDescriptor {
            name: "bias".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: representation bias vs a reference, per-room dismissal rates, and learned preference from real curation choices."
                    .into(),
            required_capabilities: vec![],
        },
        // Surprise lenses.
        RecipeDescriptor {
            name: "drift".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: how far the room distribution after a split instant has drifted from the distribution before it."
                    .into(),
            required_capabilities: vec![],
        },
        // Diffusion node layer: a single memory's motion over time.
        RecipeDescriptor {
            name: "node_motion".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens (diffusion, node layer): how a single memory has MOVED over time — its mutation volatility (decay-weighted recent-churn mass), its topic trajectory (the UDC anchors it has occupied), whether it reanchored, and a write-time anomaly verdict (churning / reanchored / stable). Reads the memory's fresh audit history."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "cohesion".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: flag the recalled memories whose content cohesion with their peers is anomalously low — the odd-ones-out."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "lens_contradiction".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: surface genuine contradictions — drawer pairs linked by a `contradicts` tunnel and KG facts with conflicting objects for the same subject+predicate key."
                    .into(),
            required_capabilities: vec![],
        },
        // Grounding / trust lens.
        RecipeDescriptor {
            name: "trust_grounded_synthesis".into(),
            version: "1.1.0".into(),
            description:
                "Reasoning lens: recall, rank by provenance trust (canonical and user above derived), and synthesize the trust-ordered set."
                    .into(),
            required_capabilities: vec![NeuronKitCapability::Synthesize],
        },
        // Associative lens.
        RecipeDescriptor {
            name: "partial_cue_recall".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: one anchor memory, three recalls — feels-like, about-this, from-then — by per-block fingerprint matching."
                    .into(),
            required_capabilities: vec![],
        },
        // Prediction lenses.
        RecipeDescriptor {
            name: "anticipate".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: learn which capture actions tend to reach a target outcome, ranked by conservative success rate."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "tunnel_successor".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: the memories an anchor points onward to by explicit tunnels, ranked by frequency."
                    .into(),
            required_capabilities: vec![],
        },
        // Federated lenses.
        RecipeDescriptor {
            name: "mind_overlap".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens (federated): privacy-preserving overlap of two estates via differentially-private fingerprint summaries."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "estate_divergence".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens (federated): how two estates' room distributions diverge, by Jensen-Shannon divergence."
                    .into(),
            required_capabilities: vec![],
        },
        // Analytics lenses.
        RecipeDescriptor {
            name: "association_rules".into(),
            version: "1.0.0".into(),
            description:
                "Recall a frame, project each drawer's categorical facets into a co-occurrence matrix, and mine pairwise association rules."
                    .into(),
            required_capabilities: vec![NeuronKitCapability::AssociationRuleMining],
        },
        RecipeDescriptor {
            name: "formal_concepts".into(),
            version: "1.0.0".into(),
            description:
                "Recall a frame, build a formal context whose attributes are each drawer's trust, lattice anchors, sensitivity, and filing facets, mine bounded formal concepts — emergent provenance and about-ness clusters — derive cover deltas (structural lens over the concept order) over the mined concept set, and compute the bounded Duquenne–Guigues canonical basis of sound logical implications."
                    .into(),
            required_capabilities: vec![NeuronKitCapability::FormalConceptAnalysis],
        },
        RecipeDescriptor {
            name: "apriori_rules".into(),
            version: "1.0.0".into(),
            description:
                "Read the estate's audit log and mine multi-antecedent association rules via the Apriori algorithm."
                    .into(),
            required_capabilities: vec![NeuronKitCapability::AssociationRuleMining],
        },
        // Temporal lenses (Lenses 1-3, Time+Prediction).
        RecipeDescriptor {
            name: "moment".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: OR-reduce the primary window's fingerprints into a temporal signature and rank comparison windows by Hamming proximity."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "rhythm".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: FFT over a time-bucketed fingerprint bit series to surface the dominant periodic activity patterns."
                    .into(),
            required_capabilities: vec![],
        },
        RecipeDescriptor {
            name: "precedence".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: fold the estate's audit trail into T-matrix deltas and rank the antecedents most predictive of a target field-value coordinate."
                    .into(),
            required_capabilities: vec![],
        },
        // Information-theoretic lens (Lens 4, Topics).
        RecipeDescriptor {
            name: "complexity".into(),
            version: "1.0.0".into(),
            description:
                "Reasoning lens: Shannon entropy (and optional mutual information) over the distribution of a label field across the recalled set."
                    .into(),
            required_capabilities: vec![],
        },
        // Steerable-fusion recipe: one parameterized recipe over the named
        // RecallShape preset roster.
        RecipeDescriptor {
            name: "shaped_recall".into(),
            version: "1.0.0".into(),
            description:
                "Recall a query with a named signed-weight RecallShape preset applied — forward, exclude, suppress, or invert individual fusion lanes (and bound the candidate frontier) by selecting one of the roster presets, instead of the uniform balanced fusion."
                    .into(),
            required_capabilities: vec![],
        },
        // Exploratory-recall recipe: random walk with restart from a seed drawer
        // over a wing's tunnel graph (GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4). Consumes
        // SubstrateML::RandomWalks::walk_with_restart.
        RecipeDescriptor {
            name: "recall_exploratory".into(),
            version: "1.0.0".into(),
            description:
                "Walk with restart from a seed drawer over a wing's tunnel graph and return the most-visited drawers ranked by visit frequency."
                    .into(),
            required_capabilities: vec![NeuronKitCapability::ExploratoryRecall],
        },
        // Distilled-recall recipe: exact-search geometry with inline
        // distilled-representation hydration. The ContextDistillLib converter
        // runs at read time, so every row renders without a sweep dependency.
        RecipeDescriptor {
            name: "distilled_recall".into(),
            version: "2.0.0".into(),
            description:
                "Distilled recall: exact-search geometry over originals with the \
                whole-document compression — identical ranking to \
                exact search, smaller payloads, per-hit token counts."
                    .into(),
            required_capabilities: vec![],
        },
        // Escalation-ladder recall recipe (D10): runs cheap-first stages and
        // stops at the first confident result. Stage 1 = session_hybrid preset,
        // Stage 2 = PreciseRecall hamming+text. Federation is not included.
        RecipeDescriptor {
            name: "walk_recall".into(),
            version: "1.0.0".into(),
            description:
                "Escalation-ladder recall: run a cheap session_hybrid stage first and stop \
                when the top-gap is confident (≥ 0.25); escalate to a precise hamming+text \
                re-rank only when Stage 1 is insufficient. Faster than precise recall for \
                the common case; falls back gracefully when the estate needs the extra precision."
                    .into(),
            required_capabilities: vec![],
        },
        // Composed-recall executor: gather, sequence, select and return slots
        // filled by the caller's configuration. Sequences GLK verbs only.
        RecipeDescriptor {
            name: crate::composed_recall::COMPOSED_RECALL_NAME.into(),
            version: "1.0.0".into(),
            description: "Composed recall: gather memory sets (recall doors, tunnel chain walks), bound them by \
                the filter, order and split them into units, score each unit per signal, keep units by \
                threshold, apply explicit revisions, pick latest, trace or change, and return the picked \
                units' bodies within a per-unit budget."
                .into(),
            required_capabilities: vec![],
        },
    ]
}
