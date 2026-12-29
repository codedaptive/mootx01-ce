// codechi:test zut
use super::*;
use ort::tensor::TensorElementType::Int64;

type Signature = Vec<(&'static str, Option<TensorElementType>)>;

const ARCTIC: [&str; 4] = ["input_high", "input_mid", "input_low", "attention_mask"];
const GLICLASS: [&str; 5] = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"];

fn fa_inputs() -> Signature {
    vec![("input_high", Some(Float16)), ("input_mid", Some(Float16)), ("input_low", Some(Float16)),
        ("attention_mask", Some(Float16))]
}

fn gliclass_inputs() -> Signature {
    with(fa_inputs(), |s| s.push(("label_pool", Some(Float16))))
}

fn with(mut signature: Signature, edit: impl FnOnce(&mut Signature)) -> Signature {
    edit(&mut signature);
    signature
}

#[test]
fn check_onnx_signature_accepts_the_float16_inputs_and_the_named_output() {
    let logits16: Signature = vec![("logits", Some(Float16))];
    let rows: [(&str, Signature, Signature, &[&str], bool); 14] = [
        ("FA graph", fa_inputs(), logits16.clone(), &ARCTIC, true),
        ("float32 logits", fa_inputs(), vec![("logits", Some(Float32))], &ARCTIC, true),
        ("inputs in another order", with(fa_inputs(), |s| s.reverse()), logits16.clone(), &ARCTIC, true),
        ("another output beside logits", fa_inputs(), vec![("hidden", Some(Float32)), ("logits", Some(Float16))], &ARCTIC, true),
        ("missing attention_mask", with(fa_inputs(), |s| { s.pop(); }), logits16.clone(), &ARCTIC, false),
        ("extra input", with(fa_inputs(), |s| s.push(("token_type_ids", Some(Float16)))), logits16.clone(), &ARCTIC, false),
        ("input_high twice", with(fa_inputs(), |s| s[1] = ("input_high", Some(Float16))), logits16.clone(), &ARCTIC, false),
        ("int64 input_low", with(fa_inputs(), |s| s[2].1 = Some(Int64)), logits16.clone(), &ARCTIC, false),
        ("input not a tensor", with(fa_inputs(), |s| s[0].1 = None), logits16.clone(), &ARCTIC, false),
        ("no logits output", fa_inputs(), vec![("scores", Some(Float16))], &ARCTIC, false),
        ("int64 logits", fa_inputs(), vec![("logits", Some(Int64))], &ARCTIC, false),
        ("logits not a tensor", fa_inputs(), vec![("logits", None)], &ARCTIC, false),
        ("GLiClass graph", gliclass_inputs(), logits16.clone(), &GLICLASS, true),
        ("GLiClass without label_pool", fa_inputs(), logits16.clone(), &GLICLASS, false),
    ];
    for (case, inputs, outputs, expected_inputs, accepted) in rows {
        assert_eq!(check_onnx_signature(&inputs, &outputs, expected_inputs, "logits"), accepted, "{case}");
    }
}
