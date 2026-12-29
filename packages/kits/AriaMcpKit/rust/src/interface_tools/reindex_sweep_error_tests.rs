// codechi:test rit
use super::ReindexSweepError;
use genius_locus_kit::{GeniusLocusKitError, VerbDispatchError};

#[test]
fn reindex_sweep_error_maps_and_describes_the_failure() {
    let estate_uuid = [0x11; 16];
    // The first five rows compare Debug forms; the last compares Display text.
    let rows: [(&str, String, String); 6] = [
        (
            "estate not open stays typed",
            format!("{:?}", ReindexSweepError::from_verb(VerbDispatchError::EstateNotOpen { estate_uuid })),
            format!("{:?}", ReindexSweepError::EstateNotOpen { estate_uuid }),
        ),
        (
            "another verb error is Failed with its text",
            format!("{:?}", ReindexSweepError::from_verb(VerbDispatchError::EstateQuiesced { estate_uuid })),
            format!(
                "{:?}",
                ReindexSweepError::Failed(
                    "the addressed estate (11111111-1111-1111-1111-111111111111) is quiesced and not \
                     accepting new work; drain and close it before reuse"
                        .into()
                )
            ),
        ),
        (
            "glk estate not open stays typed",
            format!("{:?}", ReindexSweepError::from_glk("fact vector pass: page failed", GeniusLocusKitError::EstateNotOpen { estate_uuid })),
            format!("{:?}", ReindexSweepError::EstateNotOpen { estate_uuid }),
        ),
        (
            "another glk error is Failed with context",
            format!("{:?}", ReindexSweepError::from_glk("fact vector pass: page failed", GeniusLocusKitError::CounterExhausted)),
            format!("{:?}", ReindexSweepError::Failed("fact vector pass: page failed: CounterExhausted".into())),
        ),
        (
            "poisoned lock",
            format!("{:?}", ReindexSweepError::lock_poisoned(())),
            format!("{:?}", ReindexSweepError::Failed("reindex: coordinator lock poisoned".into())),
        ),
        (
            "display of estate not open",
            ReindexSweepError::EstateNotOpen { estate_uuid }.to_string(),
            "the addressed estate (11111111-1111-1111-1111-111111111111) is not open; open it before \
             issuing verbs"
                .to_string(),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, got, expected)| (got != expected).then(|| format!("{name}: got {got}, expected {expected}")))
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
