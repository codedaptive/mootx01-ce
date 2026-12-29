use super::*;

#[test]
fn resident_step_feed_names_inputs_then_states() {
    let cases = [
        (RESIDENT_PREFILL_INPUTS, ["input_ids", "attention_mask", "position"],
         vec![("input_ids".into(), 11), ("attention_mask".into(), 22), ("position".into(), 33),
              ("state_b".into(), 44), ("state_a".into(), 55)]),
        (RESIDENT_DECODE_INPUTS, ["input_ids", "attention_mask", "cache_pos"],
         vec![("input_ids".into(), 11), ("attention_mask".into(), 22), ("cache_pos".into(), 33),
              ("state_b".into(), 44), ("state_a".into(), 55)]),
    ];
    for (names, expected_names, expected) in cases {
        assert_eq!(names, expected_names);
        assert_eq!(resident_step_feed(names, [11, 22, 33], vec![("state_b".into(), 44), ("state_a".into(), 55)]), expected);
    }
}
