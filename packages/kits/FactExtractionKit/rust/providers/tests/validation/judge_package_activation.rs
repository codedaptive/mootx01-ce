//! One test per shipped ONNX judge package: its activation descriptor must
//! succeed, report the export receipt's measured peak, and report a peak at
//! least as large as its installed bytes. Run alone with
//! `judge_package_activation::`, without the accuracy run. The Swift twin is
//! `packageActivation` for the two coreai packages.
use crate::activation_check::activation_check;
use crate::load_shipped_package::load_shipped_package;
use crate::measure_inputs::measure_inputs;

#[test]
fn j_v23_int4_onnx_passes_the_activation_descriptor() {
    activate("J-v23-int4-onnx");
}

#[test]
fn j_v30_int4_onnx_passes_the_activation_descriptor() {
    activate("J-v30-int4-onnx");
}

fn activate(package_name: &str) {
    let Some((ship_dir, _test_set)) = measure_inputs() else { return };
    let (dir, package) = load_shipped_package(&ship_dir, package_name);
    activation_check(package_name, &dir, &package);
}
