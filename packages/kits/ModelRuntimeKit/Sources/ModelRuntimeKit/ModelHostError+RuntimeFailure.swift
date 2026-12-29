extension ModelHostError {
    static func runtimeFailure(forLoadError error: any Error) -> RuntimeFailure {
        if let classed = RuntimeFailure.classed(error) { return classed }
        if case ModelHostError.notHosted = error { return .unsupportedPackage }
        return .unavailableBackend
    }
}
