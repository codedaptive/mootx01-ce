import Foundation

/// Options for issuing a grant.
///
/// Note: `granteeEstateID` is part of the options because the verb
/// surface (`issueGrant(_:_:now:)`) takes only the issuing estate's handle,
/// these options and the issue instant; the grantee is the one party not otherwise
/// derivable at the call site.
public struct GrantOptions: Sendable {
    public let granteeEstateID: UUID
    public let scope: GrantScope
    public let custodyMode: CustodyMode
    public let lifetime: GrantLifetime
    public let contentLevel: Int
    public let reSharePermission: ReSharePermission

    public init(
        granteeEstateID: UUID,
        scope: GrantScope,
        custodyMode: CustodyMode = .mediated,
        lifetime: GrantLifetime = .permanent,
        contentLevel: Int = 0,
        reSharePermission: ReSharePermission = .none
    ) {
        self.granteeEstateID = granteeEstateID
        self.scope = scope
        self.custodyMode = custodyMode
        self.lifetime = lifetime
        self.contentLevel = contentLevel
        self.reSharePermission = reSharePermission
    }
}
