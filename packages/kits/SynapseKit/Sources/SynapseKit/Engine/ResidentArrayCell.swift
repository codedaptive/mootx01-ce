// ResidentArrayCell.swift
//
// The single owner of the live resident array when a `ResidentArrayStore`
// and a `BruteForceIndex` serve the same records.
//
// Why a shared cell: `ResidentVectorArray` is a value type over copy-on-write
// buffers (`Data`, `[VectorRecordKey]`, `[UInt64]`). When the store hands the
// index its array by value, both hold the same buffers, and the store's next
// append finds them shared and copies every one of them: a cost proportional
// to the whole array on every append, so indexing slows as the estate grows.
// Emptying the index around the append would avoid the copy but let a
// concurrent search observe an empty array.
//
// The cell removes the second holder instead. The store owns the array here;
// the index holds the cell and takes a value copy of the array only for the
// duration of one search. An append runs under the cell's lock and moves the
// buffers out, extends them in place, and puts them back without releasing
// the lock, so a search either sees the array before the append or after it,
// never an emptied or half-grown one. A search that is mid-scan keeps its own
// reference to the buffers it is reading, so an append that overlaps it
// copies once, correctly; with no search in flight the append copies nothing.

import Foundation

/// A lock-guarded holder of one `ResidentVectorArray`, shared by the store
/// that mutates it and the indexes that read it.
///
/// `@unchecked Sendable`: every access to `array` goes through `lock`.
public final class ResidentArrayCell: @unchecked Sendable {

    private let lock = NSLock()
    private var array: ResidentVectorArray
    private var generationCounter: UInt64 = 0

    /// Create a cell holding `array`.
    init(_ array: ResidentVectorArray) {
        self.array = array
    }

    /// A value copy of the current array. The copy references the cell's
    /// buffers, so a mutation that runs while the copy is alive copies them.
    public func read() -> ResidentVectorArray {
        lock.lock()
        defer { lock.unlock() }
        return array
    }

    /// Replace the array wholesale.
    func replace(_ newArray: ResidentVectorArray) {
        lock.lock()
        defer { lock.unlock() }
        array = newArray
        generationCounter &+= 1
    }

    /// Mutate the array in place under the lock. The body may move buffers
    /// out of `array` and put them back; no reader sees the intermediate state.
    func mutate<R>(_ body: (inout ResidentVectorArray) -> R) -> R {
        lock.lock()
        defer { lock.unlock() }
        generationCounter &+= 1
        return body(&array)
    }

    /// Changes whenever the array changes. A reader that derived a cache from
    /// the array (the index's per-item slot map) compares it to detect that
    /// the store has appended or tombstoned since.
    public var generation: UInt64 {
        lock.lock()
        defer { lock.unlock() }
        return generationCounter
    }
}
