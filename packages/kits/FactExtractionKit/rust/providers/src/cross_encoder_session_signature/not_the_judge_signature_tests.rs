// codechi:test zut
//! Unit test for `NOT_THE_JUDGE_SIGNATURE`: it is the contract's refusal text.
use super::*;

#[test]
fn not_the_judge_signature_is_the_contract_text() {
    assert_eq!(NOT_THE_JUDGE_SIGNATURE, "cross-encoder judge model is not input_ids, attention_mask -> p_true");
}
