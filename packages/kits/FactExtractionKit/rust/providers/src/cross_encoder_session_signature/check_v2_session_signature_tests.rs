// codechi:test rit
use super::*;
use TensorElementType::{Float16, Float32, Int64};

type Tensor = (&'static str, Option<TensorElementType>, Option<&'static [i64]>);

const REFUSAL: &str = "cross-encoder judge model is not input_high, input_mid, input_low, attention_mask -> logits";
const ROW: &[i64] = &[1, 512];
const HIGH: Tensor = ("input_high", Some(Float16), Some(ROW));
const MID: Tensor = ("input_mid", Some(Float16), Some(ROW));
const LOW: Tensor = ("input_low", Some(Float16), Some(ROW));
const MASK: Tensor = ("attention_mask", Some(Float16), Some(ROW));
const LOGITS: Tensor = ("logits", Some(Float32), Some(&[1, 4]));

#[test]
fn only_the_v2_judge_signature_at_max_tokens_and_scores_columns_is_accepted() {
    let cases: Vec<(&str, Vec<Tensor>, Vec<Tensor>, Option<&str>)> = vec![
        ("the signature", vec![HIGH, MID, LOW, MASK], vec![LOGITS], None),
        ("inputs in another order", vec![MASK, LOW, HIGH, MID], vec![LOGITS], None),
        ("float16 logits", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float16), Some(&[1, 4]))], None),
        ("dynamic logits dims", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[-1, -1]))], None),
        ("dynamic batch, fixed columns", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[-1, 4]))], None),
        ("no attention_mask", vec![HIGH, MID, LOW], vec![LOGITS], Some(REFUSAL)),
        ("an extra input", vec![HIGH, MID, LOW, MASK, ("token_type_ids", Some(Float16), Some(ROW))], vec![LOGITS], Some(REFUSAL)),
        ("input_high twice", vec![HIGH, HIGH, LOW, MASK], vec![LOGITS], Some(REFUSAL)),
        ("input_ids instead of the split", vec![("input_ids", Some(Int64), Some(ROW)), MASK], vec![LOGITS], Some(REFUSAL)),
        ("int64 attention_mask", vec![HIGH, MID, LOW, ("attention_mask", Some(Int64), Some(ROW))], vec![LOGITS], Some(REFUSAL)),
        ("input not a tensor", vec![HIGH, MID, ("input_low", None, None), MASK], vec![LOGITS], Some(REFUSAL)),
        ("input of another length", vec![HIGH, MID, ("input_low", Some(Float16), Some(&[1, 256])), MASK], vec![LOGITS], Some(REFUSAL)),
        ("input with a dynamic dim", vec![HIGH, MID, LOW, ("attention_mask", Some(Float16), Some(&[1, -1]))], vec![LOGITS], Some(REFUSAL)),
        ("input of batch 2", vec![("input_high", Some(Float16), Some(&[2, 512])), MID, LOW, MASK], vec![LOGITS], Some(REFUSAL)),
        ("input of rank 1", vec![HIGH, MID, LOW, ("attention_mask", Some(Float16), Some(&[512]))], vec![LOGITS], Some(REFUSAL)),
        ("input with no shape", vec![HIGH, MID, LOW, ("attention_mask", Some(Float16), None)], vec![LOGITS], Some(REFUSAL)),
        ("no output", vec![HIGH, MID, LOW, MASK], vec![], Some(REFUSAL)),
        ("an extra output", vec![HIGH, MID, LOW, MASK], vec![LOGITS, ("p_true", Some(Float32), Some(&[1]))], Some(REFUSAL)),
        ("output renamed", vec![HIGH, MID, LOW, MASK], vec![("scores", Some(Float32), Some(&[1, 4]))], Some(REFUSAL)),
        ("int64 logits", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Int64), Some(&[1, 4]))], Some(REFUSAL)),
        ("logits not a tensor", vec![HIGH, MID, LOW, MASK], vec![("logits", None, None)], Some(REFUSAL)),
        ("logits of another width", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[1, 3]))], Some(REFUSAL)),
        ("logits of batch 2", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[2, 4]))], Some(REFUSAL)),
        ("logits of rank 3", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[1, 4, 1]))], Some(REFUSAL)),
        ("logits of rank 1", vec![HIGH, MID, LOW, MASK], vec![("logits", Some(Float32), Some(&[4]))], Some(REFUSAL)),
    ];
    for (label, inputs, outputs, expected) in cases {
        let reason = match check_v2_session_signature(&inputs, &outputs, 512, 4) {
            Ok(()) => None,
            Err(FactExtractionError::InvalidRequest(reason)) => Some(reason),
            Err(other) => panic!("{label}: {other:?}"),
        };
        assert_eq!(reason.as_deref(), expected, "{label}");
    }
}
