// tournament/is_strongly_connected.rs
//
// The `is_strongly_connected` function.

use super::reachable_count::reachable_count;

/// Whether the directed win graph (edge `i → j` when `win_edge[i][j]`)
/// is strongly connected. A digraph is strongly connected iff, from one
/// vertex, all are reachable AND it is reachable from all (checked on
/// the transposed graph). Two integer-indexed iterative traversals.
pub(super) fn is_strongly_connected(win_edge: &[Vec<bool>], n: usize) -> bool {
    if n <= 1 {
        return true;
    }
    let forward = reachable_count(n, |from, to| win_edge[from][to]);
    if forward != n {
        return false;
    }
    let reverse = reachable_count(n, |from, to| win_edge[to][from]);
    reverse == n
}
