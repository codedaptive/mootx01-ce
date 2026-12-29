// codechi:test zut
use neuron_kit::preference_cap_records::preference_cap_records;
use neuron_kit::preference_producer::PreferenceRecord;

fn record(index: usize, endorsements: i64, dismissals: i64) -> PreferenceRecord {
    PreferenceRecord {
        label: format!("drawer-{index:03}"),
        endorsements,
        dismissals,
    }
}

fn baseline(end: usize) -> Vec<PreferenceRecord> {
    (0..end).map(|i| record(i, 0, 1)).collect()
}

#[test]
fn preference_cap_records_cases() {
    let under_cap = vec![record(0, 5, 0), record(1, 0, 0), record(2, 1, 9)];

    let mut higher_score = baseline(201);
    higher_score[200] = record(200, 1, 1);
    let mut higher_score_expected = baseline(199);
    higher_score_expected.push(record(200, 1, 1));

    let mut ordered_output = baseline(201);
    ordered_output[150] = record(150, 3, 0);
    ordered_output[7] = record(7, 0, 2);
    let mut ordered_expected = baseline(200);
    ordered_expected[150] = record(150, 3, 0);
    ordered_expected[7] = record(7, 0, 2);

    let mut saturating_sum = baseline(201);
    saturating_sum[0] = record(0, i64::MAX, 1);
    let mut saturating_expected = baseline(200);
    saturating_expected[0] = record(0, i64::MAX, 1);

    let cases = [
        ("under cap unchanged", under_cap.clone(), under_cap),
        ("over cap trimmed with label tie", baseline(201), baseline(200)),
        ("higher score kept", higher_score, higher_score_expected),
        ("output label ordered", ordered_output, ordered_expected),
        ("saturating sum", saturating_sum, saturating_expected),
    ];

    for (name, input, expected) in cases {
        assert_eq!(preference_cap_records(input), expected, "{name}");
    }
}
