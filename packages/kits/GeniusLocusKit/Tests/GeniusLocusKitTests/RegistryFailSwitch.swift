// RegistryFailSwitch.swift
// The switch behind FailingRegistryRowStore, used by EncoderLaneOffTests;
// design notes in EncoderActivationTests.swift.

/// Fails every `encoder_models` read once `fail()` is called; reads pass
/// before that, so provisioning seeds and reads the registry as usual.
/// `hold()` parks every later `encoder_models` read in `gate()` until
/// `release()`, so a test can run `close` while an activation is suspended
/// in its registry read.
actor RegistryFailSwitch {
    private(set) var failing = false
    private var holding = false
    private var parked: [CheckedContinuation<Void, Never>] = []
    func fail() { failing = true }
    func hold() { holding = true }
    func gate() async {
        guard holding else { return }
        await withCheckedContinuation { parked.append($0) }
    }
    /// Returns once at least one read is parked in `gate()`.
    func waitForParkedRead() async {
        while parked.isEmpty { await Task.yield() }
    }
    func release() {
        holding = false
        let waiting = parked
        parked = []
        waiting.forEach { $0.resume() }
    }
}
