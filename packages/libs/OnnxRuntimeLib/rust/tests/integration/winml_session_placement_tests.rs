#![cfg(windows)]

#[path = "winml_test_support.rs"]
mod support;

use std::collections::BTreeMap;

use onnx_runtime_lib::{initialize, open_rung_session, ComputeUnit};
use ort::session::SessionInputValue;
use ort::tensor::TensorElementType;
use ort::value::{Tensor, ValueType};

#[test]
fn vitisai_plugin_places_encoder_nodes_on_provider() {
    initialize(Some(&support::runtime_library())).expect("initialize ONNX Runtime");
    let profile = support::fresh_dir("profile").join("orl-profile");
    let opened = open_rung_session(
        ComputeUnit::NeuralEngine,
        &support::model_path(),
        Some(support::fresh_dir("placement-cache").as_path()),
        &BTreeMap::new(),
        |builder| builder.with_profiling(&profile),
    )
    .expect("open the neural-engine rung");
    assert_eq!(opened.placement, "vitisai");
    let mut session = opened.session;
    let inputs: Vec<SessionInputValue<'_>> = session.inputs.iter().map(|input| {
        let ValueType::Tensor { ty, shape, .. } = &input.input_type else {
            panic!("input {} is not a tensor", input.name);
        };
        let shape: Vec<usize> = shape.iter().map(|dim| usize::try_from((*dim).max(1)).expect("tensor dimension fits usize")).collect();
        let count = shape.iter().product();
        match ty {
            TensorElementType::Int64 => Tensor::from_array((shape, vec![1_i64; count])).expect("create i64 input").into(),
            TensorElementType::Int32 => Tensor::from_array((shape, vec![1_i32; count])).expect("create i32 input").into(),
            TensorElementType::Float32 => Tensor::from_array((shape, vec![0.0_f32; count])).expect("create f32 input").into(),
            other => panic!("unsupported tensor type {other:?} for input {}", input.name),
        }
    }).collect();
    drop(session.run(inputs.as_slice()).expect("run encoder model"));
    let profile_path = session.end_profiling().expect("end profiling");
    let profile = std::fs::read_to_string(&profile_path).expect("read profile");
    let compact: String = profile.chars().filter(|c| !c.is_whitespace()).collect();
    let count = compact.matches("\"provider\":\"VitisAIExecutionProvider\"").count();
    assert!(count > 0, "no VitisAI nodes in profile {profile_path}");
    eprintln!("VitisAI provider nodes: {count}");
}
