use crate::error::{RecipeError, RecipeRunError, SubstrateError};
use crate::migration_ranking::{lost_concepts, rank, PlanOutcome};

use super::migration_benchmark_telemetry::{emit_recipe_complete_mb, emit_recipe_start_mb};
use super::{CoreReport, CorpusEntry, OriginEntry, PlanInput, PlanResultCore, RecipeSubstrate};

/// Run the migration-benchmark orchestration over `substrate`.
///
/// Sequence, per plan in input order: derive a branch, capture each
/// migratable origin entry (recording the minted id), benchmark the
/// branch against the id-correlated corpus, compute the lost set. Then
/// `migration_ranking::rank` applies the C-13 gate and ranks survivors. Each
/// disqualified plan's branch is marked through `RecipeSubstrate::disqualify_branch`.
/// Nothing is discarded by this function.
///
/// `now` is the caller's clock in epoch milliseconds, the recall clock unit.
/// The function reads no wall clock: the recipe-start and recipe-complete
/// telemetry share the timestamp `now / 1000` (seconds).
///
/// Errors: `DuplicatePlanName` on a repeated
/// plan name, `InsufficientBranches { minimum: 1, provided: 0 }` on empty
/// `plans`. Both are raised BEFORE any substrate call.
pub fn run_migration_benchmark<S: RecipeSubstrate>(
    substrate: &mut S,
    plans: &[PlanInput],
    origin: &[OriginEntry],
    now: i64,
) -> Result<CoreReport, RecipeRunError> {
    if plans.is_empty() {
        return Err(RecipeError::InsufficientBranches {
            minimum: 1,
            provided: 0,
        }
        .into());
    }
    // DoS bounds (see MAX_MIGRATION_PLANS / MAX_MIGRATION_ORIGIN_ENTRIES):
    // refuse an over-large fan-out before deriving any branch. An unbounded
    // plans x entries product holds the coordinator lock for an unbounded span.
    // The MCP tool caps these too; this check protects every caller of the recipe.
    if plans.len() > crate::error::MAX_MIGRATION_PLANS {
        return Err(RecipeError::TooManyPlans {
            count: plans.len(),
            maximum: crate::error::MAX_MIGRATION_PLANS,
        }
        .into());
    }
    if origin.len() > crate::error::MAX_MIGRATION_ORIGIN_ENTRIES {
        return Err(RecipeError::TooManyOriginEntries {
            count: origin.len(),
            maximum: crate::error::MAX_MIGRATION_ORIGIN_ENTRIES,
        }
        .into());
    }
    let names: Vec<String> = plans.iter().map(|p| p.name.clone()).collect();
    if let Some(dup) = crate::migration_ranking::first_duplicate(&names) {
        return Err(RecipeError::DuplicatePlanName(dup).into());
    }

    // Emit recipe-start after all precondition guards, so the metric fires only
    // when the body will run. `now` is caller-supplied, and no clock is read inside
    // the engine. `now` arrives in epoch milliseconds (the recall clock's unit);
    // the recipe-run `ts` is epoch seconds (SPEC § 11.1), so it is divided by 1000.
    // Start and complete share this timestamp.
    let start_ts = now as f64 / 1000.0;
    emit_recipe_start_mb(start_ts);

    // Partition the origin ONCE — migratable vs dropped is plan-independent.
    let mut migratable: Vec<&OriginEntry> = Vec::new();
    let mut dropped: Vec<String> = Vec::new();
    for entry in origin {
        if entry.content.trim().is_empty() {
            dropped.push(entry.id.clone());
        } else {
            migratable.push(entry);
        }
    }

    let mut plan_results: Vec<PlanResultCore> = Vec::with_capacity(plans.len());
    let mut outcomes: Vec<PlanOutcome> = Vec::with_capacity(plans.len());
    for plan in plans {
        let branch_id = substrate.derive_branch(&plan.name)?;
        let mut corpus: Vec<CorpusEntry> = Vec::with_capacity(migratable.len());
        for entry in &migratable {
            let minted = substrate.capture(
                &branch_id,
                &entry.content,
                &plan.room,
                &plan.lattice_code,
                &plan.embedding_model_id,
                plan.sensitivity,
            )?;
            corpus.push(CorpusEntry {
                id: minted,
                content: entry.content.clone(),
            });
        }
        let outcome = substrate.benchmark(&branch_id, &corpus)?;
        let lost = lost_concepts(&dropped, &outcome.not_found);
        plan_results.push(PlanResultCore {
            name: plan.name.clone(),
            branch_id,
            recall_overlap: outcome.recall_overlap,
            mean_reciprocal_rank: outcome.mean_reciprocal_rank,
            lost: lost.clone(),
        });
        outcomes.push(PlanOutcome {
            name: plan.name.clone(),
            recall_overlap: outcome.recall_overlap,
            mean_reciprocal_rank: outcome.mean_reciprocal_rank,
            lost,
        });
    }

    let ranked = rank(&outcomes);

    // Mark each disqualified plan's branch with the shared reason (B-3, C-5). The
    // mark is the only write: the branch stays Active until a confirmed discard.
    // Marking runs after ranking, so a survivor's branch is never touched.
    for d in &ranked.disqualified {
        let branch_id = plan_results
            .iter()
            .find(|p| p.name == d.name)
            .map(|p| p.branch_id.as_str())
            .ok_or_else(|| {
                SubstrateError::new(
                    "disqualify_branch",
                    format!("no branch recorded for disqualified plan {}", d.name),
                )
            })?;
        substrate.disqualify_branch(branch_id, &d.reason())?;
    }

    // Emit recipe-complete. plan_count is computed before this call, so the
    // return value is identical whether monitoring is on or off (C-Det).
    let plan_count = plans.len();
    emit_recipe_complete_mb(plan_count, start_ts);

    Ok(CoreReport {
        plan_results,
        rankings: ranked.rankings,
        disqualified: ranked.disqualified,
        winner: ranked.winner,
    })
}
