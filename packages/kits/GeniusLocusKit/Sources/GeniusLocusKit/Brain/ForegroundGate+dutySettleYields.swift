extension ForegroundGate {
    var dutySettleYields: Bool {
        #if DEBUG
        Self.dutySettleProbe?()
        #endif
        return isBusy
    }
}
