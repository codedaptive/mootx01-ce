use crate::npz::read_npz;
use crate::onnx_tiny_reference::{
    member, package_or_skip, prefill_tokens, probability_difference, references, sequences, top_token,
};
use fact_extraction_kit_providers::test_support::{onnx_tiny_fed_logits, onnx_tiny_teacher_forced_logits};

const BAR: f64 = 0.01;
const REUSED_TOKENS: usize = 4;

#[test]
fn onnx_tiny_parity_is_within_the_bar() {
    let Some(package) = package_or_skip() else { return };
    let references = references(&package);
    let (mut worst, mut positions, mut equal) = (0.0_f64, 0_usize, 0_usize);
    onnx_tiny_teacher_forced_logits(&package, prefill_tokens(&package), &sequences(&references), |index, rows| {
        let members = read_npz(&references[index].path).unwrap();
        let expected = member(&members, "logits.npy");
        let width = expected.shape[1];
        assert_eq!(rows.len(), expected.shape[0], "prompt {index}: rows");
        for (row, expected_row) in rows.iter().zip(expected.f32s().unwrap().chunks_exact(width)) {
            assert_eq!(row.len(), width, "prompt {index}: logits width");
            worst = worst.max(probability_difference(row, expected_row));
            equal += usize::from(top_token(row) == top_token(expected_row));
            positions += 1;
        }
    }).unwrap();
    println!("onnx-tiny-parity prompts={} positions={positions} max_abs={worst} argmax_equal={equal}/{positions}",
        references.len());
    assert!(worst <= BAR, "largest probability difference {worst} is past {BAR}");
}

#[test]
fn onnx_tiny_prefix_reuse_matches_a_fresh_prefill() {
    let Some(package) = package_or_skip() else { return };
    let prefill = prefill_tokens(&package);
    let reference = references(&package).swap_remove(0);
    assert!(reference.tokens.len() > REUSED_TOKENS, "reference too short for the reuse row");
    let extended: Vec<u32> = reference.prompt.iter().chain(&reference.tokens[..REUSED_TOKENS]).copied().collect();
    let fed = onnx_tiny_fed_logits(&package, prefill, &[reference.prompt.clone(), extended.clone()]).unwrap();
    let (kept, reused) = &fed[1];
    assert_eq!(*kept, reference.prompt.len(), "the second prompt keeps the first prompt's slots");
    let mut fresh = Vec::new();
    onnx_tiny_teacher_forced_logits(&package, prefill, &[(extended, Vec::new())], |_, mut rows| fresh = rows.remove(0))
        .unwrap();
    let difference = probability_difference(reused, &fresh);
    println!("onnx-tiny-reuse kept={kept} fed={REUSED_TOKENS} max_abs={difference}");
    assert!(difference <= BAR, "reuse differs from a fresh prefill by {difference}");
}
