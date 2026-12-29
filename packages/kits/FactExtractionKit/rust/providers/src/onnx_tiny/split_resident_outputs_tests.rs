use super::*;

#[test]
fn split_resident_outputs_keeps_logits_and_states() {
    let names = vec!["state_a".into(), "state_b".into()];
    let cases = [
        (vec![("state_b".into(), 2), ("extra".into(), 9), ("logits".into(), 3), ("state_a".into(), 1)], Some(3),
         vec![("state_a".into(), 1), ("state_b".into(), 2)]),
        (vec![("state_b".into(), 2), ("extra".into(), 9), ("state_a".into(), 1)], None,
         vec![("state_a".into(), 1), ("state_b".into(), 2)]),
    ];
    for (outputs, logits, states) in cases {
        assert_eq!(split_resident_outputs(outputs, &names), (logits, states));
    }
}
