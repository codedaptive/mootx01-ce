import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - LearnMode

/// Whether the reference is held by pointer or its content was ingested.
/// Per cookbook § 2.4 bit 12 (a single-bit field). `.byReference` (0) keeps
/// only the handle; `.byIngestion` (1) means the content was pulled into
/// the estate at learn time.
public enum LearnMode: Int, Sendable, Codable {
    case byReference = 0
    case byIngestion = 1
}
