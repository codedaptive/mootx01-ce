// codechi:test zut
use super::*;
use ort::tensor::TensorElementType::{Float16, Int64};

type Signature = Vec<(&'static str, Option<TensorElementType>)>;

fn fge_inputs() -> Signature {
    vec![("input_high", Some(Float16)), ("input_mid", Some(Float16)), ("input_low", Some(Float16)),
        ("attention_mask", Some(Float16)), ("label_pool", Some(Float16))]
}

fn with(mut signature: Signature, edit: impl FnOnce(&mut Signature)) -> Signature {
    edit(&mut signature);
    signature
}

#[test]
fn check_gliclass_graph_accepts_the_named_inputs_and_logits_at_least_the_label_count_wide() {
    let logits: Signature = vec![("logits", Some(Float16))];
    let refused = Err("invalid GLiClass finder member".to_string());
    let masked = || with(fge_inputs(), |s| s.push(("text_mask", Some(Float16))));
    let rows: [(&str, Signature, Signature, Option<i64>, bool, Result<(), String>); 12] = [
        ("FGE graph", fge_inputs(), logits.clone(), Some(32), false, Ok(())),
        ("width equal to the labels", fge_inputs(), logits.clone(), Some(20), false, Ok(())),
        ("width one short", fge_inputs(), logits.clone(), Some(19), false, refused.clone()),
        ("dynamic width", fge_inputs(), logits.clone(), Some(-1), false, Ok(())),
        ("width unknown", fge_inputs(), logits.clone(), None, false, Ok(())),
        ("label_pool missing", with(fge_inputs(), |s| { s.pop(); }), logits.clone(), Some(32), false, refused.clone()),
        ("extra input", with(fge_inputs(), |s| s.push(("token_type_ids", Some(Float16)))), logits.clone(), Some(32),
            false, refused.clone()),
        ("int64 input", with(fge_inputs(), |s| s[0].1 = Some(Int64)), logits.clone(), Some(32), false,
            refused.clone()),
        ("no logits output", fge_inputs(), vec![("scores", Some(Float16))], Some(32), false, refused.clone()),
        ("mask accepted with true", masked(), logits.clone(), Some(32), true, Ok(())),
        ("mask refused with false", masked(), logits.clone(), Some(32), false, refused.clone()),
        ("no mask with true", fge_inputs(), logits.clone(), Some(32), true, refused.clone()),
    ];
    for (case, inputs, outputs, width, text_features, expected) in rows {
        assert_eq!(check_gliclass_graph(&inputs, &outputs, width, 20, text_features), expected, "{case}");
    }
}
