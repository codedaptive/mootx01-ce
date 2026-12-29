// codechi:test zut
use super::*;

#[test]
fn prefill_inputs_pads_to_the_fixed_shape() {
    let rows: [(&str, &[u32], usize, Option<PrefillInputs>); 5] = [
        ("three of five", &[7, 8, 9], 5,
            Some(PrefillInputs { ids: vec![7, 8, 9, 0, 0], mask: vec![1, 1, 1, 0, 0], position: 2 })),
        ("exactly the shape", &[4, 5], 2, Some(PrefillInputs { ids: vec![4, 5], mask: vec![1, 1], position: 1 })),
        ("one token", &[151_643], 3, Some(PrefillInputs { ids: vec![151_643, 0, 0], mask: vec![1, 0, 0], position: 0 })),
        ("past the shape", &[1, 2, 3], 2, None),
        ("empty", &[], 4, None),
    ];
    for (name, prompt, length, expected) in rows {
        assert_eq!(prefill_inputs(prompt, length), expected, "{name}");
    }
    assert_eq!(prefill_inputs(&[u32::MAX], 2), None, "an id past Int32");
}
