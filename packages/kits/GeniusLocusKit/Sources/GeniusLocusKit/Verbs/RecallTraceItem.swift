import Foundation
import SubstrateTypes
import LocusKit

// MARK: - Substrate noun re-exports for seam consumers
//
// NeuronKit's dreaming and maintenance daemons use these value types in
// their seam protocols. Re-exporting them through GeniusLocusKit lets those
// files import ONLY GeniusLocusKit, eliminating the ProposeFrame ambiguity
// that arises when both GeniusLocusKit and LocusKit are imported directly
// (both modules define `ProposeFrame` with different `ProposalKind` types).

/// Recall-trace row re-export. The dreaming daemon reads these through
/// `DreamingSubstrateReader.recentRecallTraces`.
public typealias RecallTraceItem = LocusKit.RecallTraceItem
