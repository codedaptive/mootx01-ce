// AllocProbe.swift
//
// A heap-allocation counter for tests: how many blocks a piece of code
// allocates, and how many bytes it holds live at its peak.
//
// This is the Swift counterpart of the Rust test target's counting global
// allocator (rust/tests/alloc_probe/). Swift has no allocator hook of that
// kind, so the probe uses the one Darwin offers: libmalloc calls the global
// `malloc_logger` function pointer on every malloc, calloc, realloc and free
// (it is the hook Instruments and `MallocStackLogging` use). The probe sets it
// for the length of a measurement and clears it afterwards. Swift's own
// allocations (class instances, array and string buffers, boxed closures,
// `Data` storage) all come from malloc, so they are counted.
//
// Two scopes:
//
//   - `thisThreadOnly: true` counts only events on the calling thread. For
//     synchronous code that stays on one thread (a scoring loop), nothing
//     another thread does can reach the count: it is exact.
//   - `measureAsync` counts only events made while the measuring *task* is the
//     running task, on whatever thread it runs. An `await` that hops to
//     another executor (the storage layer's row store does) keeps the same
//     task, so the work done there is counted, and the work of every other
//     task in the process is not: the other suites of the test target run in
//     parallel with this one, and a process-wide count would carry their
//     allocations. Work a callee hands to a task of its own (a child task or a
//     detached one) is not counted.
//
// Live bytes are tracked with `malloc_size` of each block at its allocation
// and at its free (libmalloc calls the logger before the block is released, so
// the size is still readable). A realloc is counted as an allocation of the
// new block and its old block is not subtracted (its size cannot be read
// after the move), and a block the measured code allocates but another thread
// frees is never subtracted: both can only overstate the peak, the safe
// direction for the one assertion made on it ("far below the table"). A free
// of a block allocated before the measurement lowers the running total, so the
// peak is the highest net total the measured code itself built up.
//
// Every probe-using test sits in ONE `.serialized` suite (FloatTableScanTests)
// so two measurements never overlap and share the global hook (the hook is one
// process-wide function pointer; a second measurement would reset its counters
// under the first).
//
// This file holds the hook and its install; the measurements are in
// AllocProbe+Measure.swift and their result type in AllocReading.swift.

import Foundation
import Synchronization

#if canImport(Darwin)
import Darwin

// libmalloc's `malloc_logger` calls these flag bits (malloc/stack_logging.h).
private let logTypeAlloc: UInt32 = 2
private let logTypeDealloc: UInt32 = 4
/// vm_allocate / vm_deallocate / mapped-file events: address-space traffic,
/// not heap blocks.
private let logTypeVM: UInt32 = 16 | 32 | 128

// The hook runs inside malloc on any thread, so its state is atomics and it
// allocates nothing itself.
private let probeAllocations = Atomic<Int>(0)
private let probeLiveBytes = Atomic<Int>(0)
private let probePeakBytes = Atomic<Int>(0)
/// The pthread whose events are counted, or 0 for every thread.
private let probeThread = Atomic<UInt>(0)
/// The Swift task whose events are counted, or 0 for every task.
private let probeTask = Atomic<UInt>(0)

/// The task running on the calling thread, or nil off a task. This is the
/// runtime's own entry point (`Task.swift` declares it the same way); the
/// standard library does not expose it.
@_silgen_name("swift_task_getCurrent")
private func runningTaskPointer() -> UnsafeMutableRawPointer?

private func currentTaskID() -> UInt { UInt(bitPattern: runningTaskPointer()) }

private func currentThreadID() -> UInt { UInt(bitPattern: pthread_self()) }

/// The function libmalloc calls for every heap event while installed. Signature
/// per malloc/stack_logging.h: (type, arg1, arg2, arg3, result, skip).
///  - malloc / calloc: type has `alloc`; arg2 = size, result = block.
///  - free:            type has `dealloc`; arg2 = block.
///  - realloc:         type has both; arg2 = old block, arg3 = new size,
///                     result = new block.
private let probeHook: @convention(c) (UInt32, UInt, UInt, UInt, UInt, UInt32) -> Void = {
    type, _, arg2, _, result, _ in
    if type & logTypeVM != 0 { return }
    let onlyThread = probeThread.load(ordering: .relaxed)
    if onlyThread != 0 && onlyThread != currentThreadID() { return }
    let onlyTask = probeTask.load(ordering: .relaxed)
    if onlyTask != 0 && onlyTask != currentTaskID() { return }
    let isAlloc = type & logTypeAlloc != 0
    let isDealloc = type & logTypeDealloc != 0
    if isAlloc {
        probeAllocations.wrappingAdd(1, ordering: .relaxed)
        if result != 0 {
            let size = malloc_size(UnsafeRawPointer(bitPattern: result))
            let live = probeLiveBytes.wrappingAdd(Int(size), ordering: .relaxed).newValue
            probePeakBytes.max(live, ordering: .relaxed)
        }
    } else if isDealloc && arg2 != 0 {
        let size = malloc_size(UnsafeRawPointer(bitPattern: arg2))
        probeLiveBytes.wrappingSubtract(Int(size), ordering: .relaxed)
    }
}

enum AllocProbe {
    /// The address of libmalloc's `malloc_logger` variable, found at run time
    /// (the symbol is exported but not declared in a public header). Nil if
    /// this libmalloc does not export it, in which case no measurement can be
    /// made and `measure` reports that rather than a count of zero.
    private nonisolated(unsafe) static let loggerSlot: UnsafeMutablePointer<UnsafeMutableRawPointer?>? = {
        // RTLD_DEFAULT is ((void *)-2).
        guard let symbol = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "malloc_logger") else {
            return nil
        }
        return symbol.assumingMemoryBound(to: UnsafeMutableRawPointer?.self)
    }()

    /// True when the hook can be installed on this system.
    static var isAvailable: Bool { loggerSlot != nil }

    static func begin(thisThreadOnly: Bool, thisTaskOnly: Bool) {
        probeAllocations.store(0, ordering: .relaxed)
        probeLiveBytes.store(0, ordering: .relaxed)
        probePeakBytes.store(0, ordering: .relaxed)
        probeThread.store(thisThreadOnly ? currentThreadID() : 0, ordering: .relaxed)
        probeTask.store(thisTaskOnly ? currentTaskID() : 0, ordering: .relaxed)
        loggerSlot?.pointee = unsafeBitCast(probeHook, to: UnsafeMutableRawPointer.self)
    }

    static func end() -> AllocReading {
        loggerSlot?.pointee = nil
        probeThread.store(0, ordering: .relaxed)
        probeTask.store(0, ordering: .relaxed)
        return AllocReading(
            allocations: probeAllocations.load(ordering: .relaxed),
            peakLiveBytes: probePeakBytes.load(ordering: .relaxed))
    }
}

#endif
