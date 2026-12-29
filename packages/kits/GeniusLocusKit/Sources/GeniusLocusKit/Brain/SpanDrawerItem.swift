import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - SpanDrawerItem (lightweight item tuple for the context seam)
//
// The duty only needs id and content from each drawer; returning a full
// LocusKit.Drawer from the context protocol creates unnecessary coupling.
// This lightweight struct is the only thing the seam crosses.

/// Minimal drawer representation for the span-encode context seam.
internal struct SpanDrawerItem: Sendable {
    let id: String
    let content: String
}
