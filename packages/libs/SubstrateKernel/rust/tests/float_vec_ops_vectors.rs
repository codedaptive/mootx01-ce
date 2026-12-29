// codechi:test zit
use substrate_kernel::float_vec_ops;

#[test]
fn l2_normalize_canonical122() {
    let output = float_vec_ops::l2_normalize(vec![1.0, 2.0, 2.0]);
    assert_eq!(output.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
               vec![0x3eaa_aaab, 0x3f2a_aaab, 0x3f2a_aaab]);
}
