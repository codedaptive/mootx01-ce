// codechi:test rit
//! Swift twin: `LatticeClassifierBackendTests.fdcPoolsMaximumProbabilityAcrossWindows`.

use model_runtime_kit::RuntimeLabel;

use crate::reduce_window_scores::reduce_window_scores;

#[test]
fn fdc_pools_maximum_probability_across_windows() {
    let labels = vec![
        RuntimeLabel { id: "work".into(), text: "work".into() },
        RuntimeLabel { id: "personal".into(), text: "personal".into() },
    ];
    let mut scores = vec![0.0; 2];
    reduce_window_scores(&mut scores, &[0.01, 0.99], &labels, true).unwrap();
    reduce_window_scores(&mut scores, &[0.92, 0.02], &labels, false).unwrap();
    assert_eq!(scores, vec![0.92, 0.99]);
}
