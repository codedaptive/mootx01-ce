public func waitForRefusalState(_ predicate: () async -> Bool) async -> Bool {
    for _ in 0..<20_000 {
        if await predicate() { return true }
        await Task.yield()
    }
    return false
}
