use mootx01_cli::community::manager_lane::os_random_bytes;

#[test]
fn draws_the_count_asked_for() {
    assert_eq!(os_random_bytes(32).len(), 32);
    assert_eq!(os_random_bytes(18).len(), 18);
    assert_eq!(os_random_bytes(0), Vec::<u8>::new());
}

/// Two 32-byte draws match with probability 2^-256, and an all-zero draw
/// (the buffer left unfilled) with the same.
#[test]
fn draws_are_filled_and_differ() {
    let first = os_random_bytes(32);
    assert_ne!(first, vec![0; 32]);
    assert_ne!(first, os_random_bytes(32));
}
