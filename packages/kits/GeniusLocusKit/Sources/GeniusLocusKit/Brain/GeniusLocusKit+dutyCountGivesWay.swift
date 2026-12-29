extension GeniusLocusKit {
    func dutyCountGivesWay() -> Bool {
        #if DEBUG
        ForegroundGate.dutyCountProbe?()
        #endif
        return foregroundGate.isBusy
    }
}
