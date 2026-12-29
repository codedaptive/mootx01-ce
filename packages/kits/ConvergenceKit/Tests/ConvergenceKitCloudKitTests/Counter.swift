// Counter: a thread-safe pull counter for the AdaptivePollScheduler tests.

// MARK: - Test helper: thread-safe counter

/// Thread-safe increment counter for asserting pull call counts in tests.
actor Counter {
    private var _value: Int = 0
    func increment() { _value += 1 }
    /// Increment and return the new value atomically within the actor.
    func incrementAndGet() -> Int { _value += 1; return _value }
    var value: Int { _value }
}
