// ScalarKernelMaxHeap.swift: the bounded max-heap behind the scalar, NEON and Metal top-K.

// MARK: - ScalarKernel heap helpers
//
// Private to the module. A small binary max-heap of
// `(distance, index)` tuples with tuple-lex ordering: a candidate
// with a SMALLER (distance, index) wins admission to the top-K.
// The heap's TOP is the worst (largest) admitted candidate; we
// evict it on every successful insertion when at capacity.

internal struct ScalarKernelMaxHeap {
    private var storage: [ScalarKernelScored] = []

    var count: Int { storage.count }

    func peek() -> ScalarKernelScored? { storage.first }

    mutating func push(_ x: ScalarKernelScored) {
        storage.append(x)
        siftUp(storage.count - 1)
    }

    mutating func pop() -> ScalarKernelScored? {
        guard !storage.isEmpty else { return nil }
        storage.swapAt(0, storage.count - 1)
        let max = storage.removeLast()
        if !storage.isEmpty { siftDown(0) }
        return max
    }

    private mutating func siftUp(_ start: Int) {
        var i = start
        while i > 0 {
            let parent = (i - 1) / 2
            if storage[i] > storage[parent] {
                storage.swapAt(i, parent)
                i = parent
            } else {
                return
            }
        }
    }

    private mutating func siftDown(_ start: Int) {
        var i = start
        let n = storage.count
        while true {
            let l = 2 * i + 1
            let r = 2 * i + 2
            var largest = i
            if l < n && storage[l] > storage[largest] { largest = l }
            if r < n && storage[r] > storage[largest] { largest = r }
            if largest == i { return }
            storage.swapAt(i, largest)
            i = largest
        }
    }
}
