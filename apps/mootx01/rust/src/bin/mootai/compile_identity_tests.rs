// codechi:test zut
use model_runtime_kit::{compile_ahead, ModelComputeUnit, ModelPackageDescriptor};

use crate::compile_line::unit_line;
use crate::loaders::loaders;
use crate::options::Options;

#[test]
fn compile_identity_refusal() {
    let descriptor = ModelPackageDescriptor::decode_json(
        br#"{"packageID":"302e61d02be7936a39bbcac58c438d4fa3fd37e031eb4020324e1287bfee9e01","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":0,"outputLimit":1,"installedBytes":0,"estimatedPeakBytes":1}"#,
    ).unwrap();
    let units = [ModelComputeUnit::Gpu, ModelComputeUnit::Cpu];
    let lines: Vec<_> = compile_ahead::compile(&descriptor, &loaders(&Options::default()), &units, None, |_, _| {})
        .into_iter().map(|unit| unit_line(&unit.model, unit.unit, &unit.outcome)).collect();
    assert_eq!(lines, [
        "302e61d02be7936a39bbcac58c438d4fa3fd37e031eb4020324e1287bfee9e01 on gpu: failed, unsupportedPackage",
        "302e61d02be7936a39bbcac58c438d4fa3fd37e031eb4020324e1287bfee9e01 on cpu: failed, unsupportedPackage",
    ]);
}
