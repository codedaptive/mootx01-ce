extension ConcurrencyGate {
    public var installedLivenessMonitor: GateLivenessMonitor? {
        livenessMonitor.withLock { $0 }
    }

    @discardableResult
    public func installLivenessMonitor(_ monitor: GateLivenessMonitor) -> Bool {
        livenessMonitor.withLock { installed in
            guard installed == nil else { return false }
            installed = monitor
            return true
        }
    }
}
