// codechi:test rit
use model_runtime_kit::RuntimeFailure;
use ort::tensor::TensorElementType::{self, Float16, Float32};

use super::check_onnx_lattice_graph;
use crate::lattice_classifier_shape::LatticeClassifierShape;

type Signature = Vec<(String, Option<TensorElementType>, Vec<i64>)>;

fn entry(name: &str, ty: TensorElementType, dims: &[i64]) -> (String, Option<TensorElementType>, Vec<i64>) {
    (name.into(), Some(ty), dims.to_vec())
}

fn fgz_inputs() -> Signature {
    vec![
        entry("input_high", Float16, &[1, 1024]),
        entry("input_mid", Float16, &[1, 1024]),
        entry("input_low", Float16, &[1, 1024]),
        entry("attention_mask", Float16, &[1, 1024]),
        entry("label_pool", Float16, &[1, 14, 1024]),
    ]
}

fn logits(ty: TensorElementType, dims: &[i64]) -> Signature {
    vec![entry("logits", ty, dims)]
}

fn with(mut signature: Signature, edit: impl FnOnce(&mut Signature)) -> Signature {
    edit(&mut signature);
    signature
}

#[test]
fn check_onnx_lattice_graph_takes_only_the_fgz_onnx_signature() {
    let refused = Err(RuntimeFailure::AssetMismatch);
    let rows: [(&str, Signature, Signature, Result<(), RuntimeFailure>); 15] = [
        ("FGZ graph, W = 14", fgz_inputs(), logits(Float16, &[1, 14]), Ok(())),
        ("W = 32", fgz_inputs(), logits(Float16, &[1, 32]), Ok(())),
        ("W = 13", fgz_inputs(), logits(Float16, &[1, 13]), refused.clone()),
        ("W dynamic", fgz_inputs(), logits(Float16, &[1, -1]), refused.clone()),
        ("W absent", fgz_inputs(), logits(Float16, &[1]), refused.clone()),
        ("no logits output", fgz_inputs(), vec![entry("scores", Float16, &[1, 14])], refused.clone()),
        ("Float32 logits", fgz_inputs(), logits(Float32, &[1, 14]), refused.clone()),
        (
            "logits plus an extra output",
            fgz_inputs(),
            with(logits(Float16, &[1, 14]), |s| s.push(entry("scores", Float16, &[1, 14]))),
            refused.clone(),
        ),
        ("no outputs", fgz_inputs(), Vec::new(), refused.clone()),
        ("label_pool missing", with(fgz_inputs(), |s| { s.pop(); }), logits(Float16, &[1, 14]), refused.clone()),
        (
            "extra segment_ids",
            with(fgz_inputs(), |s| s.push(entry("segment_ids", Float16, &[1, 1024]))),
            logits(Float16, &[1, 14]),
            refused.clone(),
        ),
        ("Float32 input", with(fgz_inputs(), |s| s[0].1 = Some(Float32)), logits(Float16, &[1, 14]), refused.clone()),
        ("input of [1, 512]", with(fgz_inputs(), |s| s[3].2 = vec![1, 512]), logits(Float16, &[1, 14]), refused.clone()),
        ("label_pool of 25 rows", with(fgz_inputs(), |s| s[4].2 = vec![1, 25, 1024]), logits(Float16, &[1, 14]), refused.clone()),
        ("untyped input", with(fgz_inputs(), |s| s[1].1 = None), logits(Float16, &[1, 14]), refused.clone()),
    ];
    for (case, inputs, outputs, expected) in rows {
        assert_eq!(check_onnx_lattice_graph(&inputs, &outputs, LatticeClassifierShape::FGZ_CLASSIFIER), expected, "{case}");
    }
}
