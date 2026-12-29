extension ConcurrencyGate {
    public func tryAcquire() async -> Bool {
        guard tryEnqueue() else { return false }
        await waitForSlot()
        return true
    }
}
