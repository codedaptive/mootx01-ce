import Foundation

extension ResidentVectorArray {
    /// Return the raw bytes for slot i as an ArraySlice, without bounds
    /// checking beyond what the guard in the caller provides.
    ///
    /// This avoids the Optional-returning public vectorBytes(at:) and the
    /// copy it implies when we know the index is in range and live.
    ///
    /// Only FloatBruteForceIndex calls this, and only after `scan` has
    /// verified ONCE that `count * stride <= storage.count`. That whole-array
    /// check is what makes the missing per-slot bound safe; without it this
    /// slices past `storage.endIndex` and traps (see the note in `scan`).
    internal func vector_bytesUnchecked(at i: Int, stride: Int) -> Data {
        let base = storage.startIndex
        let start = base + i * stride
        return storage[start..<(start + stride)]
    }
}
