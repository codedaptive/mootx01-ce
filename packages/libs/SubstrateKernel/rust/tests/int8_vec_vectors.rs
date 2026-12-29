// codechi:test zit
use substrate_kernel::int8_vec;

#[test]
#[should_panic(expected = "int8_vec::dot_query: dimension mismatch")]
fn dot_query_panics_on_dimension_mismatch() {
    int8_vec::dot_query(&[1.0, 2.0], &[1], 1.0);
}
