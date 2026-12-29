// codechi:test rit
//! The by-name promotion (`confirm_migration_promotion`): it promotes the winner,
//! refuses a disqualified plan, and refuses a plan the report never produced.

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::support::{all_frame, coord_with_parent, origin, plan, NOW};
use crate::migration_live::{confirm_migration_promotion, LiveRecipeSubstrate};
use crate::migration_orchestration::run_migration_benchmark;

// CK-LIVE-3: confirm_migration_promotion actually promotes the winner's
// post-derivation rows into the parent estate (B-3 gated second step).
// The parent was empty before; after promotion it holds the migrated rows.
#[test]
fn ck_live3_confirm_promotes_winner_into_parent() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e2", "beta")]);

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };
    assert_eq!(report.winner.as_deref(), Some("flat"));
    // Parent is still empty before confirmation (run never promotes).
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0);

    confirm_migration_promotion(&mut coord, &report, "flat", &h, NOW).expect("promote");
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 2);
}

// CK-LIVE-4: confirming a disqualified plan raises SilentConceptLoss (C-5).
#[test]
fn ck_live4_confirm_disqualified_is_silent_concept_loss() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e3", "")]); // e3 dropped

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };
    let err = confirm_migration_promotion(&mut coord, &report, "flat", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::SilentConceptLoss { lost_concepts, .. }) => {
            assert!(lost_concepts.contains(&"e3".to_string()));
        }
        other => panic!("expected SilentConceptLoss, got {other:?}"),
    }
    // Nothing was promoted (the disqualified branch's rows stay isolated).
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0);
}

// CK-LIVE-5: confirming a plan the report never produced raises
// UserConfirmationRequired (the human named an unknown branch).
#[test]
fn ck_live5_confirm_unknown_plan_requires_confirmation() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha")]);

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };
    let err =
        confirm_migration_promotion(&mut coord, &report, "ghost-plan", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action }) => {
            assert!(action.contains("ghost-plan"));
        }
        other => panic!("expected UserConfirmationRequired, got {other:?}"),
    }
}
