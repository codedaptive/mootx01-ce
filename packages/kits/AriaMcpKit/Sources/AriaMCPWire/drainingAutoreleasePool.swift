// drainingAutoreleasePool.swift
import Foundation

/// Run `body` inside its own autorelease pool and pop the pool on return.
///
/// `JSONSerialization` hands back autoreleased Foundation objects: the
/// `NSData` behind every encoded frame and the `NSDictionary`/`NSArray`
/// graph behind every parsed one. On a thread that never returns to a run
/// loop those objects stay in the thread's pool until the process exits.
/// The stdio serve is exactly that: one async job that reads a frame,
/// dispatches it, writes the reply and loops, without ever suspending back
/// to the scheduler. Measured on the ConvoMem hard-mode run: one retained
/// ~43 KB `NSData` per tool call, about 0.3 GB an hour, with the pool's
/// own pages growing alongside. Every site that bridges through
/// `JSONSerialization` on the per-request path runs under this helper so
/// the temporaries die with the call that made them. The returned value
/// is retained by the caller in the ordinary way; only the pool's extra
/// reference is released.
///
/// Only Darwin has autorelease pools; elsewhere this is `body()`.
@inline(__always)
public func drainingAutoreleasePool<T>(_ body: () throws -> T) rethrows -> T {
    #if canImport(ObjectiveC)
    try autoreleasepool(invoking: body)
    #else
    try body()
    #endif
}
