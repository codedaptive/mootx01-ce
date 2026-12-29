// codechi:test rit
//! Unit tests for `check_session_signature` (inputs exactly `input_ids`
//! and `attention_mask` int64, outputs exactly `p_true` float32).
use super::*;
use TensorElementType::{Float16, Float32, Int32, Int64};

const REFUSAL: &str = "cross-encoder judge model is not input_ids, attention_mask -> p_true";
const IDS: (&str, Option<TensorElementType>) = ("input_ids", Some(Int64));
const MASK: (&str, Option<TensorElementType>) = ("attention_mask", Some(Int64));
const P_TRUE: (&str, Option<TensorElementType>) = ("p_true", Some(Float32));

fn refused(inputs: &[(&str, Option<TensorElementType>)], outputs: &[(&str, Option<TensorElementType>)]) -> bool {
    matches!(check_session_signature(inputs, outputs), Err(FactExtractionError::InvalidRequest(reason)) if reason == REFUSAL)
}

#[test]
fn the_judge_signature_is_accepted_in_either_input_order() {
    assert!(check_session_signature(&[IDS, MASK], &[P_TRUE]).is_ok());
    assert!(check_session_signature(&[MASK, IDS], &[P_TRUE]).is_ok());
}

#[test]
fn a_missing_input_or_output_is_refused() {
    assert!(refused(&[IDS], &[P_TRUE]), "no attention_mask");
    assert!(refused(&[MASK], &[P_TRUE]), "no input_ids");
    assert!(refused(&[], &[P_TRUE]), "no inputs");
    assert!(refused(&[IDS, MASK], &[]), "no p_true");
}

#[test]
fn an_extra_input_or_output_is_refused() {
    assert!(refused(&[IDS, MASK, ("token_type_ids", Some(Int64))], &[P_TRUE]), "extra input");
    assert!(refused(&[IDS, IDS], &[P_TRUE]), "input_ids twice, no attention_mask");
    assert!(refused(&[IDS, MASK], &[P_TRUE, ("logits", Some(Float32))]), "extra output");
}

#[test]
fn a_wrong_name_is_refused() {
    assert!(refused(&[("ids", Some(Int64)), MASK], &[P_TRUE]), "input_ids renamed");
    assert!(refused(&[IDS, ("mask", Some(Int64))], &[P_TRUE]), "attention_mask renamed");
    assert!(refused(&[IDS, MASK], &[("logits", Some(Float32))]), "p_true renamed");
}

#[test]
fn a_wrong_type_is_refused() {
    assert!(refused(&[("input_ids", Some(Int32)), MASK], &[P_TRUE]), "int32 input_ids");
    assert!(refused(&[IDS, ("attention_mask", Some(Float16))], &[P_TRUE]), "float16 attention_mask");
    assert!(refused(&[IDS, MASK], &[("p_true", Some(Float16))]), "float16 p_true");
    assert!(refused(&[IDS, ("attention_mask", None)], &[P_TRUE]), "attention_mask not a tensor");
    assert!(refused(&[IDS, MASK], &[("p_true", None)]), "p_true not a tensor");
}
