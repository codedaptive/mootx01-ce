extension InstalledModelPackage {
    public func files(under asset: String) -> [File] {
        files.filter { $0.path == asset || $0.path.hasPrefix(asset + "/") }
    }
}
