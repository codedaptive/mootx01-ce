
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

extension GeniusLocusKit {
    /// Pipeline-version tag for subjects the consolidation daemon writes on
    /// vague items. Deliberately NOT `ai-v1`: these subjects are
    /// deterministic first-line caps, not AI-authored assertions, and the
    /// distinct tag lets a future miniLLM regeneration sweep target exactly
    /// this producer via `countMissingSubject(pipelineVersion:)`.
    static let consolidationSubjectPipeline = "consolidation-v1"

    /// Deterministic subject for a vague item: the rendering's first
    /// non-empty line, character-capped to the store contract. Never
    /// returns empty for the renderings `composeAndDistill` produces
    /// (it rejects all-blank clusters).
    static func vagueSubject(from rendering: String) -> String {
        let firstLine = rendering
            .split(separator: "\n", omittingEmptySubsequences: true)
            .first.map(String.init) ?? rendering
        return String(firstLine.prefix(DrawerStore.subjectLengthContract))
    }
}
