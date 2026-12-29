extension ForegroundGate {
    var rootRebuildMayContinue: Bool {
        #if DEBUG
        Self.rootRebuildStepProbe?()
        #endif
        return !isBusy
    }
}
