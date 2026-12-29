import Testing

struct ProcessQuiet: SuiteTrait, TestTrait, TestScoping {
    enum Mode: Sendable {
        case shared, exclusive
    }

    let mode: Mode

    var isRecursive: Bool { true }

    func scopeProvider(for test: Test, testCase: Test.Case?) -> ProcessQuiet? {
        testCase == nil ? nil : self
    }

    func provideScope(for test: Test,
                      testCase: Test.Case?,
                      performing function: @Sendable () async throws -> Void) async throws {
        await ProcessQuietLock.shared.acquire(mode)
        do {
            try await function()
        } catch {
            await ProcessQuietLock.shared.release(mode)
            throw error
        }
        await ProcessQuietLock.shared.release(mode)
    }
}

private actor ProcessQuietLock {
    static let shared = ProcessQuietLock()

    private var readers = 0
    private var writing = false
    private var waitingReaders: [CheckedContinuation<Void, Never>] = []
    private var waitingWriters: [CheckedContinuation<Void, Never>] = []

    func acquire(_ mode: ProcessQuiet.Mode) async {
        switch mode {
        case .shared where !writing && waitingWriters.isEmpty:
            readers += 1
        case .exclusive where !writing && readers == 0:
            writing = true
        case .shared:
            await withCheckedContinuation { waitingReaders.append($0) }
        case .exclusive:
            await withCheckedContinuation { waitingWriters.append($0) }
        }
    }

    func release(_ mode: ProcessQuiet.Mode) {
        switch mode {
        case .shared: readers -= 1
        case .exclusive: writing = false
        }
        guard readers == 0, !writing else { return }
        if !waitingReaders.isEmpty, mode == .exclusive || waitingWriters.isEmpty {
            readers = waitingReaders.count
            waitingReaders.forEach { $0.resume() }
            waitingReaders.removeAll()
        } else if !waitingWriters.isEmpty {
            writing = true
            waitingWriters.removeFirst().resume()
        }
    }
}
