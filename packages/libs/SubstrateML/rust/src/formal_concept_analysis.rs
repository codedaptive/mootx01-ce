//! Bounded Formal Concept Analysis over a materialized `FormalContext`.
//! See SUBSTRATEML_SPEC.md § 5.21 for the authoritative contract.
//! Gated against the hand-computed fixtures in the inline tests below.
//!
//! The engine is pure data-in / data-out: it takes a fully
//! materialized context (rows × attributes) and reads no estate, no
//! `MatrixO`, no clocks, no randomness. Building a context from the
//! estate lives in the cognition tier (CognitionKit `FormalConcepts`),
//! NOT this pure engine.
//!
//! Bounding contract (the reason this is "bounded" FCA):
//!   - NO full concept-lattice enumeration anywhere. Concepts are
//!     seeded by default only from frequent single attributes (`Single`
//!     mode). `Multi` mode additionally seeds from frequent 2-attribute
//!     pairs (capped by `max_seeds`); still one closure per seed;
//!     deduplicated by intent.
//!   - NO exact Kuznetsov stability. Exact stability is exponential
//!     (subset enumeration over the extent); `FormalConcept::stability`
//!     is `None` when `stability_budget == 0` (the default). Set
//!     `stability_budget > 0` to populate it via `StabilityEstimator`
//!     (sampled Bernoulli approximation — never exact subset enumeration).
//!
//! This root is over 150 lines only because of its inline tests.

mod bounded_concept_miner;
mod bounded_concept_miner_impl;
mod bounded_concept_miner_mine;
mod concept_cover_deltas;
mod concept_cover_deltas_impl;
mod cover_delta;
mod fca_bit_set;
mod fca_bit_set_impl;
mod formal_attribute;
mod formal_attribute_impl;
mod formal_concept;
mod formal_context;
mod formal_context_impl;
mod formal_context_from_row_attribute_views;
mod row_id;
mod seed_mode;
mod stability_estimator;
mod stability_estimator_impl;

pub use bounded_concept_miner::BoundedConceptMiner;
pub use concept_cover_deltas::ConceptCoverDeltas;
pub use cover_delta::CoverDelta;
pub use formal_attribute::FormalAttribute;
pub use formal_concept::FormalConcept;
pub use formal_context::FormalContext;
pub use row_id::RowId;
pub use seed_mode::SeedMode;
pub use stability_estimator::StabilityEstimator;

use fca_bit_set::FcaBitSet;

#[cfg(test)]
mod tests {
    //! Conformance fixtures — hand-computed vectors, matched EXACTLY.
    //! Five attributes in one namespace; sorted universe order (by
    //! (namespace, key, value)) is [C, A, E, B, D]:
    //!
    //! ```text
    //!   C=(adj,color,blue) < A=(adj,color,red) < E=(adj,shape,round)
    //!     < B=(adj,size,large) < D=(adj,size,small)
    //!
    //! Cohort fixture — 6 rows, two clean cohorts plus a singleton:
    //!   rows 0,1,2: {A,B}   rows 3,4: {C,D}   row 5: {E}
    //! Hand-computed closures (min_support=2 seeds A,B,C,D; E support 1):
    //!   closure([A]) = closure([B]) = [A,B]  extent [0,1,2] support 3
    //!   closure([C]) = closure([D]) = [C,D]  extent [3,4]   support 2
    //! → two concepts after intent-dedup, ordered support desc.
    //! ```
    use super::*;

    fn attr_a() -> FormalAttribute {
        FormalAttribute::new("adj", "color", "red")
    }
    fn attr_b() -> FormalAttribute {
        FormalAttribute::new("adj", "size", "large")
    }
    fn attr_c() -> FormalAttribute {
        FormalAttribute::new("adj", "color", "blue")
    }
    fn attr_d() -> FormalAttribute {
        FormalAttribute::new("adj", "size", "small")
    }
    fn attr_e() -> FormalAttribute {
        FormalAttribute::new("adj", "shape", "round")
    }

    fn cohort_context() -> FormalContext {
        FormalContext::new(&[
            vec![attr_a(), attr_b()], // 0
            vec![attr_a(), attr_b()], // 1
            vec![attr_a(), attr_b()], // 2
            vec![attr_c(), attr_d()], // 3
            vec![attr_c(), attr_d()], // 4
            vec![attr_e()],           // 5
        ])
    }

    /// Nested fixture — closures of different intent sizes:
    ///   rows 0,1,2: {A,B}   rows 3,4: {A}
    ///   closure([A]) = [A]    extent [0,1,2,3,4] support 5
    ///   closure([B]) = [A,B]  extent [0,1,2]     support 3
    fn nested_context() -> FormalContext {
        FormalContext::new(&[
            vec![attr_a(), attr_b()],
            vec![attr_a(), attr_b()],
            vec![attr_a(), attr_b()],
            vec![attr_a()],
            vec![attr_a()],
        ])
    }

    #[test]
    fn no_empty_added_attributes() {
        let deltas = ConceptCoverDeltas::covering(&chain_concepts());
        assert!(deltas.cover_deltas.iter().all(|d| !d.added_attributes.is_empty()));
    }

    #[test]
    fn single_row_extent_single_row_context() {
        let a = FormalAttribute::new("test", "color", "red");
        let context = FormalContext::new(&[vec![a.clone()]]);
        let concept = FormalConcept { extent: vec![0], intent: vec![a], support: 1, stability: None };
        assert_eq!(StabilityEstimator::estimate(&concept, &context, 100, 0xCAFEBABEDEADBEEF), 1.0);
    }

    #[test]
    fn different_seeds_produce_independent_streams() {
        let a = FormalAttribute::new("test", "color", "red");
        let b = FormalAttribute::new("test", "size", "large");
        let c = FormalAttribute::new("test", "shape", "round");
        let context = FormalContext::new(&[vec![a.clone(), b], vec![a.clone()], vec![c]]);
        let concept = FormalConcept { extent: vec![0, 1], intent: vec![a], support: 2, stability: None };
        let s1 = StabilityEstimator::estimate(&concept, &context, 200, 0xCAFEBABEDEADBEEF);
        let s2 = StabilityEstimator::estimate(&concept, &context, 200, 0xCAFEBABEDEADBEF0);
        assert!(s1 >= 0.0 && s1 <= 1.0);
        assert!(s2 >= 0.0 && s2 <= 1.0);
    }

    #[test]
    fn empty_context_no_concepts_with_budget() {
        let context = FormalContext::new(&[]);
        let mut miner = BoundedConceptMiner::new(1, 8, 8);
        miner.stability_budget = 100;
        miner.stability_seed = 0xCAFEBABEDEADBEEF;
        assert!(miner.mine(&context).is_empty());
    }

    #[test]
    fn view_with_no_attributes_contributes_empty_row() {
        let ctx = FormalContext::from_row_attribute_views(&[vec![]]);
        assert_eq!(ctx.row_count(), 1);
        assert!(ctx.attributes().is_empty());
        assert_eq!(ctx.extent(&[]), vec![0]);
    }

    #[test]
    fn round_trip_two_rows_shared_attribute() {
        let views = vec![vec![(0, 1), (1, 2)], vec![(0, 1), (2, 3)], vec![(2, 3)]];
        let ctx = FormalContext::from_row_attribute_views(&views);
        let shared = FormalAttribute::new("row", "0", "1");
        let unique_to_row_2 = FormalAttribute::new("row", "2", "3");
        assert!(ctx.attributes().contains(&shared));
        let ext_shared = ctx.extent(&[shared]);
        assert_eq!(ext_shared.len(), 2);
        assert!(ext_shared.contains(&0));
        assert!(ext_shared.contains(&1));
        let ext_unique = ctx.extent(&[unique_to_row_2]);
        assert_eq!(ext_unique.len(), 2);
        assert!(ext_unique.contains(&1));
        assert!(ext_unique.contains(&2));
    }

    #[test]
    fn duplicate_attribute_is_collapsed() {
        let ctx = FormalContext::from_row_attribute_views(&[vec![(1, 5), (1, 5)]]);
        assert_eq!(ctx.attributes().len(), 1);
        assert_eq!(ctx.attributes()[0], FormalAttribute::new("row", "1", "5"));
    }

    // -- 1. Derivation operators ------------------------------------

    #[test]
    fn extent_operator_boundaries() {
        let ctx = cohort_context();
        assert_eq!(ctx.extent(&[]), vec![0, 1, 2, 3, 4, 5]);
        let unknown = FormalAttribute::new("adj", "color", "green");
        assert!(ctx.extent(&[unknown]).is_empty());
        assert_eq!(ctx.extent(&[attr_a()]), vec![0, 1, 2]);
        assert_eq!(ctx.extent(&[attr_a(), attr_b()]), vec![0, 1, 2]);
        assert!(ctx.extent(&[attr_a(), attr_c()]).is_empty());
    }

    #[test]
    fn intent_operator_boundaries() {
        let ctx = cohort_context();
        // Sorted universe: [C, A, E, B, D] per the fixture comment.
        assert_eq!(
            ctx.intent(&[]),
            vec![attr_c(), attr_a(), attr_e(), attr_b(), attr_d()]
        );
        assert_eq!(ctx.intent(&[0, 1, 2]), vec![attr_a(), attr_b()]);
        assert_eq!(ctx.intent(&[3, 4]), vec![attr_c(), attr_d()]);
        assert!(ctx.intent(&[0, 3]).is_empty());
    }

    #[test]
    fn closure_derives_shared_intent() {
        let ctx = cohort_context();
        assert_eq!(ctx.closure(&[attr_a()]), vec![attr_a(), attr_b()]);
        assert_eq!(ctx.closure(&[attr_c()]), vec![attr_c(), attr_d()]);
        assert_eq!(ctx.closure(&[attr_e()]), vec![attr_e()]);
    }

    #[test]
    fn closure_is_idempotent() {
        let ctx = cohort_context();
        let seeds: Vec<Vec<FormalAttribute>> = vec![
            vec![attr_a()],
            vec![attr_b()],
            vec![attr_c()],
            vec![attr_e()],
            vec![],
            vec![attr_a(), attr_c()],
        ];
        for seed in seeds {
            let once = ctx.closure(&seed);
            assert_eq!(ctx.closure(&once), once);
        }
    }

    // -- 2. Miner: cohorts, dedup, ordering --------------------------

    #[test]
    fn two_cohorts_yield_two_concepts() {
        let miner = BoundedConceptMiner::new(2, 8, 8);
        let out = miner.mine(&cohort_context());
        // Four seeds (A,B,C,D) collapse to two intents; E gated by
        // min_support. Support 3 cohort precedes support 2 cohort.
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].extent, vec![0, 1, 2]);
        assert_eq!(out[0].intent, vec![attr_a(), attr_b()]);
        assert_eq!(out[0].support, 3);
        assert_eq!(out[1].extent, vec![3, 4]);
        assert_eq!(out[1].intent, vec![attr_c(), attr_d()]);
        assert_eq!(out[1].support, 2);
    }

    #[test]
    fn equal_support_tie_breaks_on_intent_key() {
        // Two cohorts of 2: both concepts support 2, intent size 2.
        // [C,D] starts at (adj,color,blue) < (adj,color,red), so the
        // [C,D] concept precedes [A,B].
        let ctx = FormalContext::new(&[
            vec![attr_a(), attr_b()],
            vec![attr_a(), attr_b()],
            vec![attr_c(), attr_d()],
            vec![attr_c(), attr_d()],
        ]);
        let out = BoundedConceptMiner::new(2, 8, 8).mine(&ctx);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].intent, vec![attr_c(), attr_d()]);
        assert_eq!(out[1].intent, vec![attr_a(), attr_b()]);
    }

    #[test]
    fn smaller_intent_precedes_larger_at_equal_support() {
        // rows 0,1: {A}; rows 2,3: {C,D} — both concepts support 2;
        // intent sizes 1 vs 2 → [A] first despite blue < red.
        let ctx = FormalContext::new(&[
            vec![attr_a()],
            vec![attr_a()],
            vec![attr_c(), attr_d()],
            vec![attr_c(), attr_d()],
        ]);
        let out = BoundedConceptMiner::new(2, 8, 8).mine(&ctx);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].intent, vec![attr_a()]);
        assert_eq!(out[1].intent, vec![attr_c(), attr_d()]);
    }

    // -- 3. Caps ------------------------------------------------------

    #[test]
    fn max_intent_size_cap_excludes() {
        // Nested fixture: closure([A]) has intent size 1, closure([B])
        // size 2. Cap at 1 keeps only the [A] concept.
        let out = BoundedConceptMiner::new(2, 1, 8).mine(&nested_context());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].extent, vec![0, 1, 2, 3, 4]);
        assert_eq!(out[0].intent, vec![attr_a()]);
        assert_eq!(out[0].support, 5);

        // Cap at 2 admits both, support-desc ordered.
        let both = BoundedConceptMiner::new(2, 2, 8).mine(&nested_context());
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].intent, vec![attr_a()]);
        assert_eq!(both[1].intent, vec![attr_a(), attr_b()]);
        assert_eq!(both[1].support, 3);
    }

    #[test]
    fn max_concepts_truncates() {
        let out = BoundedConceptMiner::new(2, 8, 1).mine(&cohort_context());
        // Truncation keeps the sort's head: the support-3 cohort.
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].intent, vec![attr_a(), attr_b()]);
        assert_eq!(out[0].support, 3);
    }

    #[test]
    fn min_support_gates() {
        let ctx = cohort_context();
        // min_support=3: only the A/B cohort survives.
        let three = BoundedConceptMiner::new(3, 8, 8).mine(&ctx);
        assert_eq!(three.len(), 1);
        assert_eq!(three[0].intent, vec![attr_a(), attr_b()]);
        // min_support=4: nothing survives.
        assert!(BoundedConceptMiner::new(4, 8, 8).mine(&ctx).is_empty());
        // min_support=0 clamps to 1: the singleton E concept appears.
        let zero = BoundedConceptMiner::new(0, 8, 8).mine(&ctx);
        assert_eq!(zero.len(), 3);
        assert_eq!(zero[2].extent, vec![5]);
        assert_eq!(zero[2].intent, vec![attr_e()]);
        assert_eq!(zero[2].support, 1);
    }

    // -- 4. Edges -----------------------------------------------------

    #[test]
    fn empty_context_mines_empty() {
        let ctx = FormalContext::new(&[]);
        assert!(BoundedConceptMiner::new(1, 8, 8).mine(&ctx).is_empty());
        assert!(ctx.extent(&[]).is_empty());
    }

    #[test]
    fn non_positive_caps_mine_empty() {
        let ctx = cohort_context();
        assert!(BoundedConceptMiner::new(2, 8, 0).mine(&ctx).is_empty());
        assert!(BoundedConceptMiner::new(2, 0, 8).mine(&ctx).is_empty());
    }

    // -- 5. Determinism and stability omission ---------------------

    #[test]
    fn two_runs_are_identical() {
        let miner = BoundedConceptMiner::new(1, 8, 8);
        let first = miner.mine(&cohort_context());
        let second = miner.mine(&cohort_context());
        assert_eq!(first, second);
    }

    #[test]
    fn stability_is_none_in_v1() {
        let out = BoundedConceptMiner::new(1, 8, 8).mine(&cohort_context());
        assert!(!out.is_empty());
        assert!(out.iter().all(|c| c.stability.is_none()));
    }

    // -- 6. Multi-seed -----------------------------------------------

    /// Bridge context:
    ///   row 0: {A, B}
    ///   row 1: {A, B}
    ///   row 2: {A, C}
    ///   row 3: {B, C}
    /// Single-seed finds {A},{B},{C}; multi-seed additionally finds {A,B}.
    fn bridge_context() -> FormalContext {
        FormalContext::new(&[
            vec![attr_a(), attr_b()],
            vec![attr_a(), attr_b()],
            vec![attr_a(), attr_c()],
            vec![attr_b(), attr_c()],
        ])
    }

    #[test]
    fn single_seed_default_matches_explicit_single() {
        let default_miner = BoundedConceptMiner::new(2, 8, 8);
        let explicit_single = BoundedConceptMiner::new_with_seed_mode(2, 8, 8, SeedMode::Single, usize::MAX);
        assert_eq!(
            default_miner.mine(&bridge_context()),
            explicit_single.mine(&bridge_context())
        );
    }

    #[test]
    fn single_seed_finds_three_concepts_on_bridge() {
        let out = BoundedConceptMiner::new(2, 8, 8).mine(&bridge_context());
        assert_eq!(out.len(), 3);
        // {A} and {B} both support 3, {C} supports 2.
        let intents: Vec<&Vec<FormalAttribute>> = out.iter().map(|c| &c.intent).collect();
        assert!(intents.contains(&&vec![attr_a()]));
        assert!(intents.contains(&&vec![attr_b()]));
        assert!(intents.contains(&&vec![attr_c()]));
    }

    #[test]
    fn multi_seed_finds_more_concepts_on_bridge() {
        let single = BoundedConceptMiner::new(2, 8, 8).mine(&bridge_context());
        let multi  = BoundedConceptMiner::new_with_seed_mode(2, 8, 8, SeedMode::Multi, usize::MAX)
            .mine(&bridge_context());
        assert!(multi.len() > single.len(), "multi-seed must find more concepts than single-seed");
    }

    #[test]
    fn multi_seed_discovers_ab_concept() {
        let miner = BoundedConceptMiner::new_with_seed_mode(2, 8, 8, SeedMode::Multi, usize::MAX);
        let out = miner.mine(&bridge_context());
        let intents: Vec<Vec<FormalAttribute>> = out.iter().map(|c| c.intent.clone()).collect();
        let ab = vec![attr_a(), attr_b()];
        assert!(intents.contains(&ab), "multi-seed must include {{A,B}} concept");
    }

    #[test]
    fn max_seeds_zero_equals_single_mode() {
        let capped = BoundedConceptMiner::new_with_seed_mode(2, 8, 8, SeedMode::Multi, 0)
            .mine(&bridge_context());
        let single = BoundedConceptMiner::new(2, 8, 8).mine(&bridge_context());
        assert_eq!(capped, single, "max_seeds=0 must produce identical results to single-seed");
    }

    #[test]
    fn max_intent_size_cap_applies_in_multi_mode() {
        let capped = BoundedConceptMiner::new_with_seed_mode(2, 1, 8, SeedMode::Multi, usize::MAX)
            .mine(&bridge_context());
        assert!(capped.iter().all(|c| c.intent.len() <= 1));
    }

    #[test]
    fn max_concepts_cap_applies_in_multi_mode() {
        let capped = BoundedConceptMiner::new_with_seed_mode(2, 8, 2, SeedMode::Multi, usize::MAX)
            .mine(&bridge_context());
        assert!(capped.len() <= 2);
    }

    #[test]
    fn multi_seed_is_deterministic() {
        let miner = BoundedConceptMiner::new_with_seed_mode(2, 8, 8, SeedMode::Multi, usize::MAX);
        let first  = miner.mine(&bridge_context());
        let second = miner.mine(&bridge_context());
        assert_eq!(first, second);
    }

    // -- 7. ConceptCoverDeltas ----------------------------------------

    fn t(value: &str) -> FormalAttribute {
        FormalAttribute::new("t", "k", value)
    }

    fn chain_concepts() -> Vec<FormalConcept> {
        vec![
            FormalConcept { extent: vec![0,1,2,3,4], intent: vec![t("a")],               support: 5, stability: None },
            FormalConcept { extent: vec![0,1,2],     intent: vec![t("a"), t("b")],        support: 3, stability: None },
            FormalConcept { extent: vec![0,1],       intent: vec![t("a"), t("b"), t("c")], support: 2, stability: None },
        ]
    }

    #[test]
    fn concept_cover_deltas_empty_input() {
        assert!(ConceptCoverDeltas::covering(&[]).cover_deltas.is_empty());
    }

    #[test]
    fn concept_cover_deltas_single_concept() {
        let single = vec![FormalConcept { extent: vec![0, 1], intent: vec![t("a")], support: 2, stability: None }];
        assert!(ConceptCoverDeltas::covering(&single).cover_deltas.is_empty());
    }

    #[test]
    fn concept_cover_deltas_disjoint_concepts() {
        let disjoint = vec![
            FormalConcept { extent: vec![0,1], intent: vec![t("a")], support: 2, stability: None },
            FormalConcept { extent: vec![2,3], intent: vec![t("b")], support: 2, stability: None },
        ];
        assert!(ConceptCoverDeltas::covering(&disjoint).cover_deltas.is_empty());
    }

    #[test]
    fn chain_yields_two_cover_deltas() {
        let deltas = ConceptCoverDeltas::covering(&chain_concepts());
        assert_eq!(deltas.cover_deltas.len(), 2);
        // Cover A→B: lower_intent {a}, added_attributes {b}
        assert_eq!(deltas.cover_deltas[0].lower_intent, vec![t("a")]);
        assert_eq!(deltas.cover_deltas[0].added_attributes, vec![t("b")]);
        // Cover B→C: lower_intent {a,b}, added_attributes {c}
        assert_eq!(deltas.cover_deltas[1].lower_intent, vec![t("a"), t("b")]);
        assert_eq!(deltas.cover_deltas[1].added_attributes, vec![t("c")]);
    }

    #[test]
    fn direct_cover_yields_one_delta() {
        let direct = vec![
            FormalConcept { extent: vec![0,1,2], intent: vec![t("a")],               support: 3, stability: None },
            FormalConcept { extent: vec![0,1],   intent: vec![t("a"), t("b"), t("c")], support: 2, stability: None },
        ];
        let deltas = ConceptCoverDeltas::covering(&direct);
        assert_eq!(deltas.cover_deltas.len(), 1);
        assert_eq!(deltas.cover_deltas[0].lower_intent, vec![t("a")]);
        let mut expected_added = vec![t("b"), t("c")];
        expected_added.sort();
        assert_eq!(deltas.cover_deltas[0].added_attributes, expected_added);
    }

    #[test]
    fn lower_intent_and_union_are_concept_intents() {
        let concepts = chain_concepts();
        let deltas = ConceptCoverDeltas::covering(&concepts);
        let all_intents: Vec<Vec<FormalAttribute>> = concepts.iter().map(|c| c.intent.clone()).collect();
        for delta in &deltas.cover_deltas {
            assert!(all_intents.contains(&delta.lower_intent), "lower_intent must be a concept's intent");
            let mut full: Vec<FormalAttribute> = delta.lower_intent.iter().chain(delta.added_attributes.iter()).cloned().collect();
            full.sort();
            full.dedup();
            assert!(all_intents.contains(&full), "lower_intent ∪ added_attributes must be a concept's intent");
        }
    }

    #[test]
    fn concept_cover_deltas_is_deterministic() {
        let first  = ConceptCoverDeltas::covering(&chain_concepts());
        let second = ConceptCoverDeltas::covering(&chain_concepts());
        assert_eq!(first, second);
    }

    #[test]
    fn concept_cover_deltas_input_order_independent() {
        let canonical = ConceptCoverDeltas::covering(&chain_concepts());
        let mut reversed_input = chain_concepts();
        reversed_input.reverse();
        let reversed = ConceptCoverDeltas::covering(&reversed_input);
        assert_eq!(canonical, reversed);
    }

    // -- 8. FormalContext::from_row_attribute_views ------------------

    #[test]
    fn from_rav_empty_produces_empty_context() {
        let ctx = FormalContext::from_row_attribute_views(&[]);
        assert_eq!(ctx.row_count(), 0);
        assert!(ctx.attributes().is_empty());
    }

    #[test]
    fn from_rav_attribute_namespace_convention() {
        // field=7, value=42 → FormalAttribute("row","7","42")
        let ctx = FormalContext::from_row_attribute_views(&[vec![(7u8, 42u8)]]);
        let expected = FormalAttribute::new("row", "7", "42");
        assert_eq!(ctx.attributes(), &[expected]);
    }

    #[test]
    fn from_rav_mining_integration() {
        // Two cohorts of 2 rows each:
        //   group A: (field 0 value 1, field 1 value 2) — rows 0,1
        //   group B: (field 0 value 3, field 1 value 4) — rows 2,3
        let views = vec![
            vec![(0u8, 1u8), (1u8, 2u8)],
            vec![(0u8, 1u8), (1u8, 2u8)],
            vec![(0u8, 3u8), (1u8, 4u8)],
            vec![(0u8, 3u8), (1u8, 4u8)],
        ];
        let ctx = FormalContext::from_row_attribute_views(&views);
        let miner = BoundedConceptMiner::new(2, 8, 8);
        let out = miner.mine(&ctx);
        assert_eq!(out.len(), 2, "two distinct cohorts → two concepts");
        let fa = |f: u8, v: u8| FormalAttribute::new("row", &f.to_string(), &v.to_string());
        let intent_a: Vec<FormalAttribute> = { let mut v = vec![fa(0,1), fa(1,2)]; v.sort(); v };
        let intent_b: Vec<FormalAttribute> = { let mut v = vec![fa(0,3), fa(1,4)]; v.sort(); v };
        let intents: Vec<Vec<FormalAttribute>> = out.iter().map(|c| c.intent.clone()).collect();
        assert!(intents.contains(&intent_a));
        assert!(intents.contains(&intent_b));
    }

    // -- 9. StabilityEstimator ------------------------------------------

    const CANONICAL_SEED: u64 = 0xCAFE_BABE_DEAD_BEEF;

    /// Dense 3-row context: all rows carry {k1, k2}.
    fn dense_context() -> FormalContext {
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let k2 = FormalAttribute::new("cv", "k2", "v2");
        FormalContext::new(&[
            vec![k1.clone(), k2.clone()],
            vec![k1.clone(), k2.clone()],
            vec![k1.clone(), k2.clone()],
        ])
    }

    /// Dense concept: extent=[0,1,2], intent=[k1,k2].
    fn dense_concept() -> FormalConcept {
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let k2 = FormalAttribute::new("cv", "k2", "v2");
        FormalConcept {
            extent: vec![0, 1, 2],
            intent: vec![k1, k2],
            support: 3,
            stability: None,
        }
    }

    /// Nested 2-row context: row 0 has {k1,k2}, row 1 has {k1} only.
    fn nested_context_stability() -> FormalContext {
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let k2 = FormalAttribute::new("cv", "k2", "v2");
        FormalContext::new(&[vec![k1.clone(), k2.clone()], vec![k1.clone()]])
    }

    #[test]
    fn stability_budget_zero_returns_zero() {
        let ctx = dense_context();
        let c = dense_concept();
        assert_eq!(
            StabilityEstimator::estimate(&c, &ctx, 0, CANONICAL_SEED),
            0.0,
            "budget=0 must return 0.0 without calling the RNG"
        );
    }

    #[test]
    fn dense_concept_stability_is_one() {
        // All Bernoulli subsets of a fully-dense extent (including the
        // empty subset, whose intent = all context attributes = concept.intent)
        // produce intent equal to concept.intent. Stability must be 1.0 exactly.
        let ctx = dense_context();
        let c = dense_concept();
        for budget in [1, 10, 100] {
            let s = StabilityEstimator::estimate(&c, &ctx, budget, CANONICAL_SEED);
            assert_eq!(s, 1.0, "dense concept stability must be exactly 1.0 at budget {budget}");
        }
    }

    #[test]
    fn stability_is_in_range() {
        let ctx = nested_context_stability();
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let c = FormalConcept { extent: vec![0, 1], intent: vec![k1], support: 2, stability: None };
        let s = StabilityEstimator::estimate(&c, &ctx, 200, CANONICAL_SEED);
        assert!((0.0..=1.0).contains(&s), "stability must be in [0.0, 1.0], got {s}");
    }

    #[test]
    fn stability_is_deterministic() {
        let ctx = nested_context_stability();
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let c = FormalConcept { extent: vec![0, 1], intent: vec![k1], support: 2, stability: None };
        let s1 = StabilityEstimator::estimate(&c, &ctx, 50, CANONICAL_SEED);
        let s2 = StabilityEstimator::estimate(&c, &ctx, 50, CANONICAL_SEED);
        assert_eq!(s1, s2, "same inputs must produce identical stability");
    }

    #[test]
    fn nested_concept_stability_near_half() {
        // Row 0: {k1,k2}, row 1: {k1}. Concept: extent=[0,1], intent=[k1].
        // Bernoulli draws: {} miss, {0} miss, {1} hit, {0,1} hit.
        // Theoretical expected = 2/4 = 0.5. Tolerance ±0.12 at budget=1000.
        let ctx = nested_context_stability();
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let c = FormalConcept { extent: vec![0, 1], intent: vec![k1], support: 2, stability: None };
        let s = StabilityEstimator::estimate(&c, &ctx, 1000, CANONICAL_SEED);
        assert!(
            (s - 0.5).abs() < 0.12,
            "nested concept stability must be near 0.5, got {s}"
        );
    }

    #[test]
    fn miner_budget_zero_leaves_stability_none() {
        // Default miner (stability_budget=0) must leave stability None.
        let out = BoundedConceptMiner::new(1, 8, 8).mine(&cohort_context());
        assert!(!out.is_empty());
        assert!(
            out.iter().all(|c| c.stability.is_none()),
            "default miner must leave stability None"
        );
    }

    #[test]
    fn miner_budget_positive_populates_stability() {
        // Miner with stability_budget > 0 must populate stability on all concepts.
        let mut miner = BoundedConceptMiner::new(1, 8, 8);
        miner.stability_budget = 50;
        miner.stability_seed = CANONICAL_SEED;
        let out = miner.mine(&cohort_context());
        assert!(!out.is_empty());
        for c in &out {
            assert!(c.stability.is_some(), "stability must be non-None for concept {:?}", c.intent);
            let s = c.stability.unwrap();
            assert!((0.0..=1.0).contains(&s), "stability out of [0,1]: {s}");
        }
    }

    #[test]
    fn miner_stability_is_deterministic() {
        let mut miner = BoundedConceptMiner::new(1, 8, 8);
        miner.stability_budget = 100;
        miner.stability_seed = CANONICAL_SEED;
        let first  = miner.mine(&cohort_context());
        let second = miner.mine(&cohort_context());
        assert_eq!(first.len(), second.len());
        for (a, b) in first.iter().zip(second.iter()) {
            assert_eq!(
                a.stability, b.stability,
                "stability mismatch: {:?} vs {:?}", a.stability, b.stability
            );
        }
    }

    // Conformance vector test: fcs-002-nested — the stability estimator must
    // produce bit-identical output for the canonical seed and budget=1000.
    // Expected value 0.519 was computed by the reference implementation; the
    // port must match exactly (same PRNG, same FNV).
    #[test]
    fn conformance_fcs002_nested_matches_swift() {
        let ctx = nested_context_stability();
        let k1 = FormalAttribute::new("cv", "k1", "v1");
        let c = FormalConcept { extent: vec![0, 1], intent: vec![k1], support: 2, stability: None };
        let s = StabilityEstimator::estimate(&c, &ctx, 1000, CANONICAL_SEED);
        assert_eq!(s, 0.519, "fcs-002-nested: Rust must match Swift value 0.519");
    }
}
