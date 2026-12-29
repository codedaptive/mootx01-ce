actor FirstCallLatch {
    private var remaining: Int
    private var waiter: CheckedContinuation<Void, Never>?

    init(count: Int) { remaining = count }

    func completed() {
        remaining -= 1
        if remaining == 0 { waiter?.resume(); waiter = nil }
    }

    func wait() async {
        if remaining == 0 { return }
        await withCheckedContinuation { waiter = $0 }
    }
}
