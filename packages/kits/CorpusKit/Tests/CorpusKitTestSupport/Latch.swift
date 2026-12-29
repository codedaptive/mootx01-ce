// A one-shot async gate: waiters suspend until it is opened, and once open it stays open.
// Shared by the unit and integration Core AI call gate suites.
public actor Latch {
    private var opened = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    public init() {}

    public func wait() async {
        if opened { return }
        await withCheckedContinuation { waiters.append($0) }
    }

    public func open() {
        opened = true
        let pending = waiters
        waiters.removeAll()
        for waiter in pending { waiter.resume() }
    }
}
