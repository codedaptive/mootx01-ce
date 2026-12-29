/// A duty's debt split into what is owed and what a batch can pay now.
public struct DutyDebtStatus: Sendable, Equatable {
    /// What the duty owes (`dutyDebt`).
    public let owed: Int
    /// The part of `owed` a batch can pay now.
    public let payable: Int
    /// Why nothing is payable while the duty's lane is off; nil otherwise.
    public let stopReason: String?

    /// A status of `owed` units, `payable` of them payable now.
    public init(owed: Int, payable: Int, stopReason: String?) {
        self.owed = owed
        self.payable = payable
        self.stopReason = stopReason
    }
}
