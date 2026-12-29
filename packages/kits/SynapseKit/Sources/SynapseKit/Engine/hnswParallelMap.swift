import Foundation

/// Per-index result slots written by `hnswParallelMap` workers. Each index is
/// written by exactly one worker and read only after every worker has
/// returned (`concurrentPerform` joins before `take`), so the unchecked
/// Sendable conformance cannot race.
private final class HNSWResultSlots<T>: @unchecked Sendable {
    private let base: UnsafeMutablePointer<T?>
    private let count: Int
    init(count: Int) {
        self.count = count
        base = .allocate(capacity: count)
        base.initialize(repeating: nil, count: count)
    }
    func set(_ i: Int, _ value: T) { base[i] = value }
    func take() -> [T] { (0..<count).map { base[$0]! } }
    deinit {
        base.deinitialize(count: count)
        base.deallocate()
    }
}

/// Run `f(0..<n)` on up to `threads` workers and return the results in INDEX
/// order.
///
/// Worker `w` takes indices w, w + workers, w + 2·workers, … (static striping,
/// no shared counter). Each result lands in its own index's slot, so the output
/// is the same array whatever the thread count or the order workers finish in.
/// `f` must read only state no worker mutates; every caller passes a closure
/// over an `HNSWGraphReader`.
func hnswParallelMap<T>(_ n: Int, threads: Int, _ f: @Sendable (Int) -> T) -> [T] {
    if threads <= 1 || n < 2 { return (0..<n).map { f($0) } }
    let workers = min(threads, n)
    let slots = HNSWResultSlots<T>(count: n)
    DispatchQueue.concurrentPerform(iterations: workers) { w in
        var i = w
        while i < n {
            slots.set(i, f(i))
            i += workers
        }
    }
    return slots.take()
}
