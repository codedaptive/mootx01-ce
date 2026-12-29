// Corpus+EncodeSpeed.swift
//
// Encode-speed helpers: `embedConcurrencyCap`, `boundedConcurrentMap`, `setEncodeSpeed`.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// Max concurrent embed operations for the current `encodeSpeed` (QoS
    /// throttle). Foreground uses all logical cores (push hard); background uses
    /// `cores / 4` (floor 1) so a large background import leaves ~75% of the
    /// machine free for the resident daemon / the user. Counted with
    /// `activeProcessorCount` on every platform. The `/ 4` divisor (x=4) is the one tuning
    /// knob — change it here to adjust background headroom.
    var embedConcurrencyCap: Int {
        let cores = ProcessInfo.processInfo.activeProcessorCount
        switch encodeSpeed {
        case .foreground: return max(1, cores)
        case .background: return max(1, cores / 4)
        }
    }

    /// Run `work` over `inputs` with at most `cap` operations in flight, results
    /// returned in input order. Bounds concurrency by processing `inputs` in
    /// contiguous batches of `cap` with a barrier between batches — the embed QoS
    /// throttle: the bound holds because each batch completes before the next starts.
    func boundedConcurrentMap<Input: Sendable, Output: Sendable>(
        _ inputs: [Input],
        cap: Int,
        _ work: @escaping @Sendable (Input) async throws -> Output
    ) async throws -> [Output] {
        precondition(cap >= 1)
        var results = [Output?](repeating: nil, count: inputs.count)
        var start = 0
        while start < inputs.count {
            let end = min(start + cap, inputs.count)
            try await withThrowingTaskGroup(of: (Int, Output).self) { group in
                for i in start..<end {
                    let input = inputs[i]
                    group.addTask { (i, try await work(input)) }
                }
                for try await (i, out) in group { results[i] = out }
            }
            start = end
        }
        return results.map { $0! }
    }

    /// Set the drain's encode SPEED. Called by the import path mapping the `mode`
    /// arg of `moot_palace_import`; affects embed fan-outs sized after this call.
    public func setEncodeSpeed(_ speed: EncodeSpeed) {
        encodeSpeed = speed
    }
}
