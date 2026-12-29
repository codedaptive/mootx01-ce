import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// What kind of extractor produced this fact. Per spec § 5.6.
/// Contiguous encoding: 6 used, 10 reserved within the 4-bit field.
///
/// The cases form a rough rigour ladder — `.manual` is human-asserted,
/// `.foundationModel` is general-purpose LLM extraction,
/// `.specializedModel` is a domain-tuned extractor, `.rulesBased` is
/// deterministic pattern matching, `.importedKG` is content lifted
/// from an external knowledge graph, and `.federated` is a fact
/// replicated from another estate.
public enum KGExtractorClass: Int, Sendable, Codable {
    case manual = 0
    case foundationModel = 1
    case specializedModel = 2
    case rulesBased = 3
    case importedKG = 4
    case federated = 5
}
