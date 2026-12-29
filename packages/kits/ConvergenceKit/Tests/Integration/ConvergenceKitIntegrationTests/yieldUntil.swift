/// Yields until `condition` holds or `limit` yields have passed, and returns whether it held.
/// The bound is a yield count, not a clock, so a state that never comes fails the caller's
/// expectation instead of hanging the test.
func yieldUntil(_ condition: () async -> Bool, limit: Int = 100_000) async -> Bool {
    for _ in 0..<limit {
        if await condition() { return true }
        await Task.yield()
    }
    return await condition()
}
