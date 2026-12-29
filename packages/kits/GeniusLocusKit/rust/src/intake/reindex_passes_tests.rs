// codechi:test zut
use super::reindex_passes;

#[test]
fn reindex_passes_slice_jobs_into_bounded_passes() {
    // (jobs, per_pass, expected slice lengths)
    let rows: [(usize, usize, Vec<usize>); 3] = [
        (25, 10, vec![10, 10, 5]),
        (10, 10, vec![10]),
        (0, 10, vec![]),
    ];
    for (count, per_pass, expected) in rows {
        let jobs = vec![0u8; count];
        let lengths: Vec<usize> = reindex_passes(&jobs, per_pass).map(<[u8]>::len).collect();
        assert_eq!(lengths, expected, "{count} jobs, per_pass {per_pass}");
    }

    // The bound: 1001 jobs one per pass stop at 1000 passes, leaving one.
    let jobs = vec![0u8; 1001];
    let lengths: Vec<usize> = reindex_passes(&jobs, 1).map(<[u8]>::len).collect();
    assert_eq!(lengths.len(), 1000, "1001 jobs, per_pass 1: pass count");
    assert_eq!(lengths.iter().sum::<usize>(), 1000, "1001 jobs, per_pass 1: items");
}
