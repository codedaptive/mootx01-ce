extension SynapseKitError {
    /// True when this error is the shadow-boundary busy refusal: the
    /// `storeUnavailable` a vector store throws while a shadow mutation
    /// transaction is open on its Storage (to an ordinary operation, a claim,
    /// or a second boundary), or that the boundary throws while an ordinary
    /// operation is in flight. False for every other case and every other
    /// `storeUnavailable` detail. Callers recognise the refusal with this
    /// instead of matching its text.
    public var isShadowMutationBusy: Bool {
        self == .storeUnavailable(ShadowMutationAdmission.busyDetail)
    }
}
