extension ModelHost {
    func refusedBackendLoad(_ packageID: String) {
        if states[packageID] == nil, inFlight[LoadKey(kind: .backend, model: packageID)] == nil,
           backend(packageID) == nil {
            record(packageID, failure: RuntimeFailure.unsupportedPackage)
        }
    }
}
