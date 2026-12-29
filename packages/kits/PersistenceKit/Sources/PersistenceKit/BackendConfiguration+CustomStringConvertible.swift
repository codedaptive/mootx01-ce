extension BackendConfiguration: CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    public var description: String {
        switch self {
        case let .sqlite(url, busyTimeout):
            "sqlite(url: \(url), busyTimeout: \(busyTimeout))"
        case let .postgresql(connectionString, poolSize, connectionTimeout, idleTimeout):
            "postgresql(host: \(postgresConfigurationHost(connectionString)), poolSize: \(poolSize), "
                + "connectionTimeout: \(connectionTimeout), idleTimeout: \(idleTimeout))"
        case .inMemory:
            "inMemory"
        }
    }

    public var debugDescription: String { "PersistenceKit.BackendConfiguration." + description }

    public var customMirror: Mirror {
        switch self {
        case let .sqlite(url, busyTimeout):
            Mirror(self, children: ["url": url, "busyTimeout": busyTimeout], displayStyle: .enum)
        case let .postgresql(connectionString, poolSize, connectionTimeout, idleTimeout):
            Mirror(
                self,
                children: [
                    "host": postgresConfigurationHost(connectionString),
                    "poolSize": poolSize,
                    "connectionTimeout": connectionTimeout,
                    "idleTimeout": idleTimeout,
                ],
                displayStyle: .enum)
        case .inMemory:
            Mirror(self, children: [:], displayStyle: .enum)
        }
    }
}
