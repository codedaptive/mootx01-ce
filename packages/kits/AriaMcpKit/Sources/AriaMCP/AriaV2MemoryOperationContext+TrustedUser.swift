// The trusted-user copy of a memory-operation context: the internal
// initializer that copies every field with `trustedUser` replaced and, when a
// user is carried, `callerID` set to the user's audit spelling; and
// `actingAsTrustedUser(_:)`, the one caller-facing way to make that copy.
extension AriaV2MemoryOperationContext {
    /// `base` with `trustedUser` replaced. With a user, `callerID` becomes
    /// `AriaV2ReviewTunnelRequest.userReviewer`, so no context carries the
    /// user's authority under another caller id; without one, `base.callerID`.
    /// The stored-property path behind `actingAsTrustedUser(_:)`.
    init(copying base: AriaV2MemoryOperationContext, trustedUser: AriaV2TrustedUser?) {
        estateID = base.estateID
        callerID = trustedUser == nil ? base.callerID : AriaV2ReviewTunnelRequest.userReviewer
        serverIdentity = base.serverIdentity
        now = base.now
        maximumSensitivity = base.maximumSensitivity
        exportableOnly = base.exportableOnly
        recallOrigin = base.recallOrigin
        usageLedger = base.usageLedger
        grantCeiling = base.grantCeiling
        grantID = base.grantID
        self.trustedUser = trustedUser
    }

    /// This context carrying `user`, with `callerID` set to
    /// `AriaV2ReviewTunnelRequest.userReviewer` and every other field
    /// unchanged: the memory mutations run under the copy decide as the user.
    func actingAsTrustedUser(_ user: AriaV2TrustedUser) -> AriaV2MemoryOperationContext {
        AriaV2MemoryOperationContext(copying: self, trustedUser: user)
    }
}
