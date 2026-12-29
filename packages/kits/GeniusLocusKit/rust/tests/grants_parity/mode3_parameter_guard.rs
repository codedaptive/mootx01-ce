// codechi:test zit
use genius_locus_kit::{CustodyMode, DriftRate, GrantLifetime, GrantOptions, GrantScope, ReSharePermission};
use uuid::Uuid;

use super::support::{NOW_F64, open_coord};

// ---------------------------------------------------------------------------
// B1 Finding #2 regression — degenerate mode-3 custody parameters guard
//
// Mirrors Swift GRT01_GrantTests tests decayDerivedRejectsZeroThreshold,
// decayDerivedRejectsTotalSharesBelowThreshold, decayDerivedRejectsTotalSharesAboveCap,
// and decayDerivedAcceptsValidParameters.
//
// A mode-3 (DecayDerived) grant with threshold=0 causes Lagrange
// reconstruction to interpolate an empty point set → DecayFieldElement::zero,
// a constant anyone can precompute, breaking the custody model. The guard
// also rejects totalShares < threshold and totalShares > 255.
// ---------------------------------------------------------------------------

/// Mode-3 with `threshold = 0` and clearance confirmed must be rejected with
/// `GrantError::InvalidCustodyParameters`.
///
/// Swift mirror: GRT01_GrantTests.decayDerivedRejectsZeroThreshold
#[test]
fn grt08a_mode3_threshold_zero_rejected() {
    use genius_locus_kit::GrantError;
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            // threshold=0 causes Lagrange interpolation over an empty share set
            // → DecayFieldElement::zero — a precomputable constant (B1 finding #2).
            threshold: 0,
            total_shares: 3,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let err = coord.issue_grant(&h, opts, NOW_F64).unwrap_err();
    assert_eq!(
        err, GrantError::InvalidCustodyParameters,
        "GRT-08a: threshold=0 must produce InvalidCustodyParameters"
    );
}

/// Mode-3 with `total_shares < threshold` and clearance confirmed must be
/// rejected — reconstruction is impossible when the share count is below the
/// threshold.
///
/// Swift mirror: GRT01_GrantTests.decayDerivedRejectsTotalSharesBelowThreshold
#[test]
fn grt08b_mode3_total_shares_below_threshold_rejected() {
    use genius_locus_kit::GrantError;
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 5,
            // total_shares < threshold: cannot reconstruct the secret.
            total_shares: 3,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let err = coord.issue_grant(&h, opts, NOW_F64).unwrap_err();
    assert_eq!(
        err, GrantError::InvalidCustodyParameters,
        "GRT-08b: total_shares < threshold must produce InvalidCustodyParameters"
    );
}

/// Mode-3 with `total_shares > 255` and clearance confirmed must be rejected —
/// the implementation cap guards against pathological share counts.
///
/// Swift mirror: GRT01_GrantTests.decayDerivedRejectsTotalSharesAboveCap
#[test]
fn grt08c_mode3_total_shares_above_cap_rejected() {
    use genius_locus_kit::GrantError;
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 2,
            // total_shares = 256 exceeds the MAX_DECAY_SHARES cap of 255.
            total_shares: 256,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let err = coord.issue_grant(&h, opts, NOW_F64).unwrap_err();
    assert_eq!(
        err, GrantError::InvalidCustodyParameters,
        "GRT-08c: total_shares > 255 must produce InvalidCustodyParameters"
    );
}

/// Valid mode-3 parameters (threshold > 0, total_shares ≥ threshold, ≤ 255,
/// clearance confirmed) must succeed — the guard must not be a spurious barrier.
///
/// Swift mirror: GRT01_GrantTests.decayDerivedAcceptsValidParameters
#[test]
fn grt08d_mode3_valid_parameters_accepted() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 2,
            total_shares: 3,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    // Must not error — valid parameters with clearance confirmed.
    coord.issue_grant(&h, opts, NOW_F64)
        .expect("GRT-08d: valid mode-3 parameters must succeed");
}
