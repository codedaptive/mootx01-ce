// codechi:test zut
// Included by #[path] from pbkdf2.rs.

use super::block_indices;

#[test]
fn final_block_indices_include_u32_max_and_end() {
    assert_eq!(
        block_indices(u32::MAX)
            .skip((u32::MAX - 2) as usize)
            .collect::<Vec<_>>(),
        vec![4_294_967_294, 4_294_967_295]
    );
}

#[test]
fn small_block_counts_produce_exact_indices() {
    assert_eq!(block_indices(3).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(block_indices(1).collect::<Vec<_>>(), vec![1]);
    assert_eq!(block_indices(0).collect::<Vec<_>>(), Vec::<u32>::new());
}
