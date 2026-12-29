//! One test per shipped ONNX judge package, named by its folder. The Swift
//! twin measures the two coreai packages the same way.
use crate::measure_package::measure_package;

#[test]
fn j_v23_int4_onnx_accuracy_holds_the_lab_figures() {
    measure_package("J-v23-int4-onnx");
}

#[test]
fn j_v30_int4_onnx_accuracy_holds_the_lab_figures() {
    measure_package("J-v30-int4-onnx");
}
