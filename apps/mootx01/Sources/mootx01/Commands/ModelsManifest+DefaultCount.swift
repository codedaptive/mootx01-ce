extension ModelsManifest {
    static func refuseSecondDefault(_ entries: [Entry]) throws {
        for kind in defaultKinds where kind != .adapter {
            guard entries.count(where: { $0.isDefault && $0.kind == kind && portRuntimes.contains($0.runtime) }) > 1 else { continue }
            throw ModelInstallError(
                "models manifest names more than one default \(kind.rawValue) for this port, which takes \(portRuntimes.joined(separator: " or "))"
            )
        }
    }
}
