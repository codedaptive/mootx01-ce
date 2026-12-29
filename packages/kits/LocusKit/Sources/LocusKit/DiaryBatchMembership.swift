import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Whether this entry is standalone or part of a batch operation.
/// Contiguous encoding, 4 cases used, raw values 4–7 reserved.
/// Per spec § 5.6, bits 10–12.
public enum DiaryBatchMembership: Int, Sendable, Codable {
    case standalone  = 0
    case batchStart  = 1
    case batchMember = 2
    case batchEnd    = 3
    // 4–7 reserved
}
