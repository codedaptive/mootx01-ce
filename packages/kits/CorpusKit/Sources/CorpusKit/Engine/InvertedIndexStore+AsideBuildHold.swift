#if DEBUG
extension InvertedIndexStore {
    func setAsideBuildHold(_ hold: (@Sendable () async -> Void)?) {
        asideBuildHold = hold
    }

    func holdAsideBuild(token: UInt64) async {
        guard let asideBuildHold, heldAsideToken != token else { return }
        heldAsideToken = token
        await asideBuildHold()
    }
}
#endif
