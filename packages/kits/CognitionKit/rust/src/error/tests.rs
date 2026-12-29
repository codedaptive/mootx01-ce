// codechi:test zit
//! Over 150 lines: tests only; the small-files rule starts a new test file past 300 lines.
use super::*;

// ── RecipeError cases ─────────────────────────────────────────────────────

#[test]
fn descriptions_mirror_swift() {
    let e = RecipeError::DuplicatePlanName("same".into());
    let s = format!("{}", e);
    assert!(s.contains("duplicatePlanName"));
    assert!(s.contains("'same'"));

    let e2 = RecipeError::SilentConceptLoss {
        branch_id: "b1".into(),
        lost_concepts: vec!["a".into(), "b".into()],
    };
    let s2 = format!("{}", e2);
    assert!(s2.contains("silentConceptLoss"));
    assert!(s2.contains("2 concept"));

    let e3 = RecipeError::InsufficientBranches {
        minimum: 1,
        provided: 0,
    };
    assert!(format!("{}", e3).contains("at least 1 branches, got 0"));
}

#[test]
fn all_recipe_error_cases_exist() {
    // The match below fails to compile when a variant has no arm. The `cases`
    // list must also name each variant by hand.
    use crate::capability::NeuronKitCapability;
    let cases: Vec<RecipeError> = vec![
        RecipeError::MissingCapability(NeuronKitCapability::HybridRecall),
        RecipeError::InsufficientBranches {
            minimum: 2,
            provided: 1,
        },
        RecipeError::DuplicatePlanName("dup".into()),
        RecipeError::SilentConceptLoss {
            branch_id: "b1".into(),
            lost_concepts: vec!["x".into()],
        },
        RecipeError::TournamentNoWinner {
            disqualified_count: 3,
        },
        RecipeError::UserConfirmationRequired {
            action: "promote".into(),
        },
        RecipeError::TooManyPlans { count: 21, maximum: 20 },
        RecipeError::TooManyOriginEntries { count: 5001, maximum: 5000 },
        RecipeError::InvalidCap { value: 0 },
        RecipeError::InvalidConfiguration { parameter: "gather".into(), reason: "names no source".into() },
    ];
    // Exhaustive match — compiler enforces that every arm is covered.
    for c in &cases {
        let _ = match c {
            RecipeError::MissingCapability(_) => "missingCapability",
            RecipeError::InsufficientBranches { .. } => "insufficientBranches",
            RecipeError::DuplicatePlanName(_) => "duplicatePlanName",
            RecipeError::SilentConceptLoss { .. } => "silentConceptLoss",
            RecipeError::TournamentNoWinner { .. } => "tournamentNoWinner",
            RecipeError::UserConfirmationRequired { .. } => "userConfirmationRequired",
            RecipeError::TooManyPlans { .. } => "tooManyPlans",
            RecipeError::TooManyOriginEntries { .. } => "tooManyOriginEntries",
            RecipeError::InvalidCap { .. } => "invalidCap",
            RecipeError::InvalidConfiguration { .. } => "invalidConfiguration",
        };
    }
    // Every description starts with its case-name prefix.
    assert!(format!("{}", cases[0]).contains("missingCapability"));
    assert!(format!("{}", cases[1]).contains("insufficientBranches"));
    assert!(format!("{}", cases[2]).contains("duplicatePlanName"));
    assert!(format!("{}", cases[3]).contains("silentConceptLoss"));
    assert!(format!("{}", cases[4]).contains("tournamentNoWinner"));
    assert!(format!("{}", cases[5]).contains("userConfirmationRequired"));
    assert!(format!("{}", cases[6]).contains("tooManyPlans"));
    assert!(format!("{}", cases[7]).contains("tooManyOriginEntries"));
    assert!(format!("{}", cases[8]).contains("invalidCap"));
    assert_eq!(format!("{}", cases[9]), "RecipeError.invalidConfiguration: gather names no source.");
}

// The DoS-guard refusals read byte for byte as Swift `RecipeError.description`
// (SPEC § 6; twins `tooManyPlansDescription`, `tooManyOriginEntriesDescription`).
#[test]
fn too_many_plans_description() {
    assert_eq!(
        RecipeError::TooManyPlans { count: 21, maximum: 20 }.to_string(),
        "RecipeError.tooManyPlans: 21 plans exceeds the maximum of 20."
    );
}

#[test]
fn too_many_origin_entries_description() {
    assert_eq!(
        RecipeError::TooManyOriginEntries { count: 5001, maximum: 5000 }.to_string(),
        "RecipeError.tooManyOriginEntries: 5001 origin entries exceeds the maximum of 5000."
    );
}

// ── SubstrateError ────────────────────────────────────────────────────────

#[test]
fn substrate_error_fields_and_description() {
    let err = SubstrateError::new("derive_branch", "estate locked");
    assert_eq!(err.operation, "derive_branch");
    assert_eq!(err.detail, "estate locked");
    // Description format: "SubstrateError.{op}: {detail}".
    assert_eq!(
        format!("{}", err),
        "SubstrateError.derive_branch: estate locked"
    );
}

#[test]
fn substrate_error_equatable() {
    let a = SubstrateError::new("recall", "timeout");
    let b = SubstrateError::new("recall", "timeout");
    let c = SubstrateError::new("capture", "timeout");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

// ── RecipeRunError ────────────────────────────────────────────────────────

#[test]
fn recipe_run_error_recipe_arm() {
    let inner = RecipeError::DuplicatePlanName("plan-x".into());
    let err = RecipeRunError::Recipe(inner.clone());
    // Description delegates to the inner RecipeError — no extra prefix.
    assert_eq!(format!("{}", err), format!("{}", inner));
    assert!(format!("{}", err).contains("duplicatePlanName"));
}

#[test]
fn recipe_run_error_substrate_arm() {
    let inner = SubstrateError::new("benchmark", "corpus empty");
    let err = RecipeRunError::Substrate(inner.clone());
    // Description delegates to SubstrateError.
    assert_eq!(format!("{}", err), format!("{}", inner));
    assert!(format!("{}", err).contains("SubstrateError.benchmark"));
}

#[test]
fn recipe_run_error_from_recipe_error() {
    // `From<RecipeError> for RecipeRunError`.
    let inner = RecipeError::TournamentNoWinner {
        disqualified_count: 2,
    };
    let err: RecipeRunError = inner.clone().into();
    assert_eq!(err, RecipeRunError::Recipe(inner));
}

#[test]
fn recipe_run_error_from_substrate_error() {
    // `From<SubstrateError> for RecipeRunError`.
    let inner = SubstrateError::new("recall", "index missing");
    let err: RecipeRunError = inner.clone().into();
    assert_eq!(err, RecipeRunError::Substrate(inner));
}

#[test]
fn recipe_run_error_equatable() {
    let a = RecipeRunError::Recipe(RecipeError::TournamentNoWinner {
        disqualified_count: 2,
    });
    let b = RecipeRunError::Recipe(RecipeError::TournamentNoWinner {
        disqualified_count: 2,
    });
    let c = RecipeRunError::Recipe(RecipeError::TournamentNoWinner {
        disqualified_count: 3,
    });
    let d = RecipeRunError::Substrate(SubstrateError::new("x", "y"));
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_ne!(a, d);
}

#[test]
fn recipe_run_error_exhaustive_match() {
    // Exhaustiveness check over RecipeRunError variants. The compiler rejects
    // this match when a variant has no arm.
    fn classify(e: &RecipeRunError) -> &'static str {
        match e {
            RecipeRunError::Recipe(_) => "recipe",
            RecipeRunError::Substrate(_) => "substrate",
        }
    }
    let r = RecipeRunError::Recipe(RecipeError::DuplicatePlanName("p".into()));
    let s = RecipeRunError::Substrate(SubstrateError::new("op", "d"));
    assert_eq!(classify(&r), "recipe");
    assert_eq!(classify(&s), "substrate");
}

// ── AnchorNotInRecalledSetError ───────────────────────────────────────────

// CK-ERR-ANR-1: struct carries the anchor_id field.
#[test]
fn anchor_not_recalled_carries_anchor_id() {
    let err = AnchorNotInRecalledSetError::new("drawer-42");
    assert_eq!(err.anchor_id, "drawer-42");
}

// CK-ERR-ANR-2: Display is the exact text Swift's description gives
// (Swift twin `anchorNotRecalledDisplayMirrorsSwift`, RecipeErrorTests).
#[test]
fn anchor_not_recalled_display_mirrors_swift() {
    let err = AnchorNotInRecalledSetError::new("abc-123");
    assert_eq!(
        err.to_string(),
        "AnchorNotInRecalledSetError: anchor drawer 'abc-123' not in recalled set"
    );
}

// CK-ERR-ANR-3: equatable — same anchor_id compares equal.
#[test]
fn anchor_not_recalled_equatable() {
    let a = AnchorNotInRecalledSetError::new("x");
    let b = AnchorNotInRecalledSetError::new("x");
    let c = AnchorNotInRecalledSetError::new("y");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

// CK-ERR-ANR-4: implements std::error::Error (compile-time check).
#[test]
fn anchor_not_recalled_is_error() {
    let err: Box<dyn std::error::Error> =
        Box::new(AnchorNotInRecalledSetError::new("id"));
    assert!(!format!("{}", err).is_empty());
}
