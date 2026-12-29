use crate::activation_check::activation_check;
use crate::lab_folder::lab_folder;
use crate::load_shipped_package::load_shipped_package;
use crate::measure_inputs::measure_inputs;
use crate::measured_counts::measured_counts;
use crate::read_lab_record::read_lab_record;
use crate::read_test_set::read_test_set;
use crate::reference_gate::reference_gate;
use fact_extraction_kit::validated_confidence_floor;
use std::collections::BTreeSet;

pub fn measure_package(package_name: &str) {
    let Some((ship_dir, test_set)) = measure_inputs() else { return };
    let Some(lab_dir) = lab_folder(package_name) else {
        println!("MOOT_JUDGE_LAB_DIR is unset or empty: judge validation skipped");
        return;
    };
    let dir = ship_dir.join(package_name);
    let rows = read_test_set(&test_set);
    let lab = read_lab_record(&lab_dir);
    let row_ids: BTreeSet<String> = rows.iter().map(|row| row.row_id.clone()).collect();
    assert!(row_ids == lab.row_ids, "{package_name}: the test set's row ids are not the run_b_scores.jsonl row ids");

    let (_, package) = load_shipped_package(&ship_dir, package_name);
    activation_check(package_name, &dir, &package);
    let unit = reference_gate(package_name, &lab_dir, &package);

    let declared = package.defaults.cut.unwrap_or_else(|| panic!("{package_name}: judge_manifest.json declares no default_cut"));
    let cut = validated_confidence_floor(declared).unwrap_or_else(|error| panic!("{package_name}: default_cut {declared}: {error:?}"));
    let (true_passed, false_passed) = measured_counts(package_name, &package, &rows, cut);

    let counts = format!(
        "{package_name}: cut {cut}; measured true_passed {true_passed}, false_passed {false_passed}; \
         lab true_passed {}, false_passed {} at cut {}; bound {} true, {} false",
        lab.true_passed, lab.false_passed, lab.cut, lab.near_true, lab.near_false,
    );
    println!("{counts}; compute unit {}", unit.as_str());
    assert!(
        true_passed.abs_diff(lab.true_passed) <= lab.near_true && false_passed.abs_diff(lab.false_passed) <= lab.near_false,
        "{counts}: outside the bound",
    );
}
