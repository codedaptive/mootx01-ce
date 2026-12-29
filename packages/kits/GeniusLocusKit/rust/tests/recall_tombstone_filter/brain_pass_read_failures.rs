// codechi:test rit
use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::verbs::lexicon::VerbError;

use super::brain_passes::fingerprinted_cluster;
use super::support::{DAY, NOW};
use super::failing_tombstones::{Fault, provision_glk_estate_with_failing_tombstones};

/// A failed tombstone read is the verb's estate failure, not a missing recall
/// lane: the consolidation sweep's pool filter (a brain pass) and vague
/// recall's hop-1 probe each return `UnderlyingEstateFailure`.
#[test]
fn brain_pass_tombstone_read_failure_is_underlying_estate_failure() {
    let sweep_at = NOW + 91 * DAY;
    let cases: [(&str, bool, &str, &str); 2] = [
        // (case, sweep before arming, expected verb, expected reason prefix)
        ("consolidation sweep pool filter", false, "consolidationSweepReport", "tombstone read:"),
        ("vague recall hop-1 probe", true, "vagueRecall", "find_nearest:"),
    ];
    let mut failures = Vec::new();
    for (case, sweep_first, want_verb, want_prefix) in cases {
        let (coord, handle, _storage, armed) = provision_glk_estate_with_failing_tombstones();
        fingerprinted_cluster(&coord, &handle);
        if sweep_first {
            let produced = coord
                .consolidation_sweep(&handle, sweep_at, &ConsolidationConfig::default(), None)
                .expect("unarmed sweep");
            assert_eq!(produced, 1, "{case}: the unarmed sweep makes the vague item");
        }
        armed.arm(Fault::All);
        let err = if sweep_first {
            coord.vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32).map(|_| ())
        } else {
            coord.consolidation_sweep_report(&handle, sweep_at, &ConsolidationConfig::default(), None).map(|_| ())
        };
        let seen = armed.seen();
        armed.disarm();
        if seen < 1 {
            failures.push(format!("{case}: no tombstone read ran"));
        }
        let ok = matches!(&err, Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason }))
            if verb == want_verb && reason.starts_with(want_prefix));
        if !ok {
            failures.push(format!("{case}: want {want_verb} UnderlyingEstateFailure '{want_prefix}…', got {err:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
