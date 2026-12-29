import Foundation
import GeniusLocusKit
import LocusKit

/// Maps `NoteIR` ⇄ substrate `Drawer`/`Tunnel` over the GeniusLocusKit
/// and LocusKit **public** API only.
///
/// This is the layer where the bridge meets the substrate. It never
/// reaches a substrate primitive, schema, bitmap, or enum directly — it
/// constructs `CaptureFrame` / `TunnelCaptureFrame` values and issues
/// them through the GLK verb surface (`capture`, `recall`,
/// `recallTunnels`, `resolveNodeNames`, and `captureTunnel`).
///
/// ## Invariant I-5 (binding)
///
/// `capture` rejects any frame with an empty `content`, `room`,
/// `addedBy`, `embeddingModelID`, or `latticeAnchor.udcCode`. Import
/// therefore supplies all five non-empty on every drawer, or the note is
/// skipped before a malformed frame is ever emitted. The `udcCode` is
/// supplied from explicit frontmatter `udc` when present, and from the
/// deterministic unclassified sentinel `"000"` otherwise. Classification
/// happens in the GeniusLocusKit capture seam (one-door principle) —
/// the seam classifies the sentinel content via EideticLib on the way in
/// (Vault import/export (g)).
public struct DrawerMapping: Sendable {

    /// Default actor identifier stamped on imported drawers and tunnels
    /// when a note's frontmatter does not carry one. Non-empty so I-5's
    /// `addedBy` guard always holds.
    public var addedBy: String

    /// The default `addedBy`: the actor stamped when a note's frontmatter
    /// carries none.
    public static let defaultAddedBy = "vaultkit-import"

    /// Default embedding-model identifier stamped on imported drawers
    /// when frontmatter does not carry one. Non-empty so I-5's
    /// `embeddingModelID` guard always holds. No vectors are generated
    /// at import; the tag exists so a future model bump cannot
    /// silently compare across versions (I-4).
    public var embeddingModelID: String

    /// Fallback UDC when no explicit frontmatter `udc` is supplied. `"000"`
    /// is the unclassified sentinel; GeniusLocusKit's capture seam classifies
    /// non-empty sentinel content via EideticLib when the frame is captured,
    /// and content it cannot resolve is stored at `"000"`.
    public let fallbackUDC: String = "000"

    public init(
        addedBy: String = DrawerMapping.defaultAddedBy,
        embeddingModelID: String = importEmbeddingModelID
    ) {
        self.addedBy = addedBy
        self.embeddingModelID = embeddingModelID
    }
}
