// HLCBox.swift
//
// The stamping wrapper FilesystemBackend uses for its per-instance
// HLCGenerator.

import Foundation
import SubstrateTypes

/// Internal lock for the per-instance HLCGenerator. The generator is
/// a value type, so concurrent `send()` calls must serialise their
/// updates to it. `next` throws `QueueError.counterExhausted` when the
/// generator's last stamp has no representable successor (R-295); the
/// generator state is then unchanged, so every later call refuses too.
final class HLCBox: @unchecked Sendable {
    var generator: HLCGenerator
    let lock = NSLock()
    init(_ g: HLCGenerator) { self.generator = g }

    func next(now: Int64) throws -> HLC {
        lock.lock(); defer { lock.unlock() }
        do {
            return try generator.send(now: now)
        } catch HLCError.counterExhausted {
            throw QueueError.counterExhausted
        }
    }
}
