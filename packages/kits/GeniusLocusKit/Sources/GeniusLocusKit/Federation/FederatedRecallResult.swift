import Foundation
import LocusKit

/// The outcome of a successful grant-gated cross-estate federated read.
///
/// `federatedRecall` returns this when — and only when — the source
/// estate holds an active, unexpired grant naming the requester as
/// grantee. The result is deliberately self-describing: it carries the
/// authorizing `Grant` and both estate handles so the ARIA access
/// surface above this layer and the audit trail can
/// attribute the disclosure to a specific grant without re-querying the
/// grant store. Per federation disclosure controls,
/// attribution of which content was disclosed under which grant is the
/// load-bearing fact the answer-assembly layer needs.
///
/// Content-level sensitivity filtering **is** applied by the caller
/// (`CrossEstateFederation.federatedRecall`): drawers whose
/// `adjectiveSensitivity` exceeds `grant.contentLevel` are excluded
/// before this result is constructed, making GLK the primary enforcer.
///
/// Scope-subtree filtering **is** applied by the caller
/// (`CrossEstateFederation.federatedRecall`): drawers outside the
/// granted wing/room/lattice subtree/single row are excluded before
/// this result is constructed, making GLK the primary enforcer.
/// ARIA's scope narrowing in `ToolDispatch` remains as defense-in-depth
/// secondary.
public struct FederatedRecallResult: Sendable {

    /// The drawers recalled from the **source** estate. Hydration
    /// follows the `RecallFrame.hydrationLevel` the caller supplied; this
    /// layer does not re-hydrate. These are the source estate's rows
    /// only — never the requester's own (storage isolation is preserved
    /// because the recall runs against the source estate alone).
    public let drawers: [Drawer]

    /// Primary source-estate rows excluded only by the caller's default
    /// sensitivity ceiling, after this grant's content and scope gates. The
    /// count never includes another estate or an unauthorized source row.
    public let withheldBySensitivity: Int

    /// The grant that authorized this read. Carried so the caller and
    /// the audit trail can attribute the disclosure to a concrete,
    /// signed grant. When more than one active grant names the requester,
    /// this is the grant the gate selected as valid at `now`.
    public let grant: Grant

    /// The estate the content was read from (the grantor).
    public let sourceHandle: EstateHandle

    /// The estate that requested the read (the grantee named on `grant`).
    public let requesterHandle: EstateHandle

    /// Construct a federated-read result.
    public init(
        drawers: [Drawer],
        withheldBySensitivity: Int = 0,
        grant: Grant,
        sourceHandle: EstateHandle,
        requesterHandle: EstateHandle
    ) {
        self.drawers = drawers
        self.withheldBySensitivity = withheldBySensitivity
        self.grant = grant
        self.sourceHandle = sourceHandle
        self.requesterHandle = requesterHandle
    }
}
