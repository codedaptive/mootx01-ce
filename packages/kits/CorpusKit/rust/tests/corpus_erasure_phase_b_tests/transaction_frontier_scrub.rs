// codechi:test rit
use super::*;

/// S-249 item 2 and S-251 at the transaction boundary: the decorator records a frontier through
/// the public store after allocation but before the canonical transaction opens. The transaction
/// admits the allocated row scrubbed, retaining its identity and stamp but excluding it from derived work.
/// The direct path indexes keywords inside the transaction; the sharded import merges them from
/// shards after it. Each route runs on its own armed random-indexing device, with a filler seeded
/// before the arm. The novel text's token is absent from the filler, so a counted chunk would move
/// the vocabulary anchor.
#[test]
fn transaction_frontier_scrubs_allocated_chunk_before_derived_work() {
    let _guard = shared_lock();
    let frontier = HLC::new(T_EXPUNGE, 0, 1);
    let violations = collect_routes(vec![direct_scrub_violations(frontier), sharded_scrub_violations(frontier)]);
    assert!(violations.is_empty(), "the allocated chunk is scrubbed before derived work:\n{}", violations.join("\n"));
}
