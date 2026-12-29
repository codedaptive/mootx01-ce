extension ModelHost {
    func backendPrecheck(_ packageID: String, _ descriptor: ModelPackageDescriptor) throws
        -> ModelHostLoaders.BackendLoader {
        guard let load = loaders.backendLoader(for: descriptor) else { throw notHosted(packageID) }
        try requireAvailable(packageID)
        return load
    }
}
