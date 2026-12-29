// codechi:test zit
// One behaviour's tests (default insertion); 220 lines, stays whole under the small-files 300-line test rule.
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Default insertion
// -----------------------------------------------------------------

#[test]
fn defaults_admit_a_sane_baseline_drawer() {
    let store = make_store();
    let d = base_drawer("d1");
    let frame = make_frame(vec![]);
    let result =
        BitmapEvaluator::evaluate(&frame, std::slice::from_ref(&d), store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn currently_believe_default_excludes_superseded() {
    let store = make_store();
    let mut d = base_drawer("d1");
    d.adjective_bitmap = State::Superseded.raw_value();
    let frame = make_frame(vec![]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(result.is_empty());
}

#[test]
fn explicit_state_filter_suppresses_currently_believe_default() {
    let store = make_store();
    let mut d = base_drawer("d1");
    d.adjective_bitmap = State::Contested.raw_value();
    // Caller explicitly asks for Contested — the
    // CurrentlyBelieve default must NOT also be ANDed.
    let frame = make_frame(vec![Filter::State(State::Contested)]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn tier_boundary_default_ceiling_elevated_included_restricted_excluded() {
    // Per data-movement privacy tiers / VK-TIER-01: the Normal-tier ceiling is
    // `Elevated`. `Restricted` is Private tier and must be absent from default
    // (no-claims) recall.
    let store = make_store();

    // Elevated row (raw 16 << 6 = 1024 in adjective_bitmap) — must appear.
    let mut d_elevated = base_drawer("elevated");
    d_elevated.adjective_bitmap |= AdjectiveSensitivity::Elevated.raw_value() << 6;
    // Restricted row (raw 32 << 6 = 2048) — must be absent.
    let mut d_restricted = base_drawer("restricted");
    d_restricted.adjective_bitmap |= AdjectiveSensitivity::Restricted.raw_value() << 6;

    let frame = make_frame(vec![]);
    let result = BitmapEvaluator::evaluate(
        &frame,
        &[d_elevated.clone(), d_restricted.clone()],
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();

    assert!(
        result.iter().any(|d| d.id == "elevated"),
        "elevated drawer must appear in default (no-claims) recall after tier alignment"
    );
    assert!(
        !result.iter().any(|d| d.id == "restricted"),
        "restricted drawer must be absent from default recall (Private tier)"
    );
}

#[test]
fn sensitivity_withheld_result_counts_only_default_ceiling_exclusions() {
    let store = make_store();
    let d_normal = base_drawer("normal");
    let mut d_elevated = base_drawer("elevated");
    d_elevated.adjective_bitmap |= AdjectiveSensitivity::Elevated.raw_value() << 6;
    let mut d_restricted = base_drawer("restricted");
    d_restricted.adjective_bitmap |= AdjectiveSensitivity::Restricted.raw_value() << 6;
    let drawers = vec![d_normal, d_elevated, d_restricted];

    let normal_frame = BitmapEvaluator::evaluate_result(
        &make_frame(vec![]),
        &drawers,
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(normal_frame.rows.len(), 2);
    assert_eq!(normal_frame.withheld_by_sensitivity, 1);

    let elevated_frame = BitmapEvaluator::evaluate_result(
        &make_frame(vec![Filter::SensitivityAtMost(AdjectiveSensitivity::Secret)]),
        &drawers,
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(elevated_frame.rows.len(), 3);
    assert_eq!(elevated_frame.withheld_by_sensitivity, 0);

    let explicit_sensitivity_frame = BitmapEvaluator::evaluate_result(
        &make_frame(vec![Filter::Sensitivity(AdjectiveSensitivity::Restricted)]),
        &drawers,
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(explicit_sensitivity_frame.withheld_by_sensitivity, 0);
}

#[test]
fn secret_exclusion_unconstrained_recall() {
    // A `secret`-sensitivity drawer must never appear when the caller supplies
    // no sensitivity filter. Default ceiling is Elevated (< Secret).
    let store = make_store();

    let mut d_secret = base_drawer("secret");
    d_secret.adjective_bitmap |= AdjectiveSensitivity::Secret.raw_value() << 6;
    let d_normal = base_drawer("normal");

    let frame = make_frame(vec![]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[d_secret, d_normal], store.as_ref(), &BTreeMap::new()).unwrap();

    assert!(
        !result.iter().any(|d| d.id == "secret"),
        "secret drawer must be absent from unconstrained recall"
    );
    assert!(
        result.iter().any(|d| d.id == "normal"),
        "normal drawer must appear in unconstrained recall"
    );
}

#[test]
fn secret_exclusion_other_axis_chain() {
    // A chain that constrains the provenance axis but NOT sensitivity must still
    // exclude secret-sensitivity drawers via the default ceiling.
    let store = make_store();

    // Secret-sensitivity, unconfirmed provenance (zero provenance).
    let mut d_secret_unconfirmed = base_drawer("secret-unconfirmed");
    d_secret_unconfirmed.adjective_bitmap |= AdjectiveSensitivity::Secret.raw_value() << 6;
    d_secret_unconfirmed.provenance = 0; // Unconfirmed

    // Normal-sensitivity, normal provenance (UserConfirmed).
    let d_normal = base_drawer("normal");

    // Chain constrains provenance only (Unconfirmed). Default sensitivity ceiling
    // (Elevated) still applies, so secret is excluded.
    let frame = make_frame(vec![Filter::Unconfirmed]);
    let result = BitmapEvaluator::evaluate(
        &frame,
        &[d_secret_unconfirmed.clone()],
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert!(
        !result.iter().any(|d| d.id == "secret-unconfirmed"),
        "secret drawer must be excluded even under Unconfirmed chain"
    );

    // A secret row with matching content is also excluded when the chain
    // constrains only content — sensitivity default applies regardless.
    let mut d_secret_matching = base_drawer("secret-matching");
    d_secret_matching.adjective_bitmap |= AdjectiveSensitivity::Secret.raw_value() << 6;
    d_secret_matching.content = "needle".to_string();
    let mut d_normal_matching = base_drawer("normal-matching");
    d_normal_matching.content = "needle".to_string();
    let frame = make_frame(vec![Filter::ContentMatches("needle".to_string())]);
    let result = BitmapEvaluator::evaluate(
        &frame,
        &[d_secret_matching, d_normal_matching],
        store.as_ref(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert!(
        !result.iter().any(|d| d.id == "secret-matching"),
        "secret drawer must be absent even when content matches, sensitivity axis unconstrained"
    );
    assert!(
        result.iter().any(|d| d.id == "normal-matching"),
        "normal-matching drawer must appear under ContentMatches chain"
    );
    let _ = d_normal; // d_normal is not used by the assertions above; this binding only silences the unused warning.
}

#[test]
fn secret_reachable_with_explicit_sensitivity_constraint() {
    // A secret-sensitivity drawer IS returned when the caller explicitly constrains
    // the sensitivity axis to include secret: both `Sensitivity(Secret)` (exact
    // match) and `SensitivityAtMost(Secret)` (ceiling at secret).
    let store = make_store();

    let mut d_secret = base_drawer("secret");
    d_secret.adjective_bitmap |= AdjectiveSensitivity::Secret.raw_value() << 6;

    // Exact-match form.
    let frame = make_frame(vec![Filter::Sensitivity(AdjectiveSensitivity::Secret)]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[d_secret.clone()], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(
        result.iter().any(|d| d.id == "secret"),
        "secret drawer must be present under explicit Sensitivity(Secret) constraint"
    );

    // Ceiling form.
    let frame = make_frame(vec![Filter::SensitivityAtMost(AdjectiveSensitivity::Secret)]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[d_secret.clone()], store.as_ref(), &BTreeMap::new()).unwrap();
    assert!(
        result.iter().any(|d| d.id == "secret"),
        "secret drawer must be present under explicit SensitivityAtMost(Secret) constraint"
    );
}
