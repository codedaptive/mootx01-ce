// tournament/reachable_count.rs
//
// The `reachable_count` function.

/// Counts vertices reachable from vertex 0 over `has_edge`. Iterative
/// DFS with a visited array; no recursion.
pub(super) fn reachable_count(n: usize, has_edge: impl Fn(usize, usize) -> bool) -> usize {
    let mut visited = vec![false; n];
    let mut stack = vec![0usize];
    visited[0] = true;
    let mut reached = 1;
    while let Some(vertex) = stack.pop() {
        for (neighbour, seen) in visited.iter_mut().enumerate() {
            if !*seen && has_edge(vertex, neighbour) {
                *seen = true;
                reached += 1;
                stack.push(neighbour);
            }
        }
    }
    reached
}
