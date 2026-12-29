// codechi:test rit
//! The derivation quality rank step's order of work inside its body.

/// The derivation quality rank step rewinds the derivation acceptance cursor
/// after its rank backfill and outcome spellings.
#[test]
fn the_rank_step_rewinds_the_derivation_acceptance_cursor() {
    let src = include_str!("../../src/commands/upgrade.rs");
    let step = src.find("fn run_derivation_quality_rank_backfill(").expect("the rank step");
    let end = step + src[step..].find("fn run_canonical_payload_convergence(").expect("the next step");
    let body = &src[step..end];
    let spellings = body.find("normalize_derivation_outcome_spellings(storage").expect("the spellings pass");
    let rewind = body.find("rewind_derivation_acceptance(&coordinator, &handle)").expect("the step must rewind the cursor");
    assert!(spellings < rewind, "the rewind follows the spellings");
}

/// The derivation quality rank step re-derives the typed fact results that an
/// earlier build filed under a retired typed revision, after the outcome
/// spellings and before the cursor rewind, and reports it. This step is Rust-only.
#[test]
fn the_rank_step_rederives_retired_typed_fact_results() {
    let src = include_str!("../../src/commands/upgrade.rs");
    let step = src.find("fn run_derivation_quality_rank_backfill(").expect("the rank step");
    let end = step + src[step..].find("fn run_canonical_payload_convergence(").expect("the next step");
    let body = &src[step..end];
    let spellings = body.find("normalize_derivation_outcome_spellings(storage").expect("the spellings pass");
    let typed = body.find("genius_locus_kit_migrations::rederive_retired_typed_fact_results(storage, Some(admission))")
        .expect("the step must re-derive the retired typed fact results");
    let rewind = body.find("rewind_derivation_acceptance(&coordinator, &handle)").expect("the cursor rewind");
    assert!(spellings < typed && typed < rewind, "spellings, then the re-derivation, then the rewind");
    assert!(body.contains("typed.marked"), "the step reports the sources it marked");
}
