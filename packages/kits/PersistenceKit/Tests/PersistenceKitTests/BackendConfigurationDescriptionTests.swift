import Foundation
import Testing
import PersistenceKit

private enum DefaultPrinted {
    case sqlite(url: URL, busyTimeout: TimeInterval)
    case inMemory
}

private func dumped(_ value: some Any) -> String {
    var output = ""
    dump(value, to: &output)
    return output
}

struct BackendConfigurationDescriptionTests {
    @Test
    func postgresqlPrintingNamesOnlyTheHost() {
        let connectionString = "postgres://moot_user:s3cretPW@db.example.com:5432/estate"
        let backend = BackendConfiguration.postgresql(connectionString: connectionString)
        let estate = EstateConfiguration(estateID: UUID(), backend: backend)
        let pinned = String(describing: backend)
            == "postgresql(host: db.example.com, poolSize: 10, connectionTimeout: 5.0, idleTimeout: 300.0)"
        #expect(pinned)
        let outputs = [
            String(describing: backend), String(reflecting: backend), dumped(backend),
            String(describing: estate), String(reflecting: estate), dumped(estate),
        ]
        for (index, output) in outputs.enumerated() {
            let namesHost = output.contains("db.example.com")
            let carriesPassword = output.contains("s3cretPW")
            let carriesString = output.contains(connectionString)
            #expect(namesHost, "output \(index) names the host")
            #expect(!carriesPassword, "output \(index) carries the password")
            #expect(!carriesString, "output \(index) carries the connection string")
        }
    }

    @Test
    func sqliteAndInMemoryPrintAsSwiftDefault() {
        let url = URL(fileURLWithPath: "/tmp/estate.sqlite")
        #expect(String(describing: BackendConfiguration.sqlite(url: url, busyTimeout: 2.5))
                == String(describing: DefaultPrinted.sqlite(url: url, busyTimeout: 2.5)))
        #expect(String(describing: BackendConfiguration.sqlite(url: url, busyTimeout: 2.5))
                == "sqlite(url: file:///tmp/estate.sqlite, busyTimeout: 2.5)")
        #expect(String(describing: BackendConfiguration.inMemory) == String(describing: DefaultPrinted.inMemory))
        #expect(String(describing: BackendConfiguration.inMemory) == "inMemory")
        #expect(String(reflecting: BackendConfiguration.sqlite(url: url, busyTimeout: 2.5))
                == "PersistenceKit.BackendConfiguration.sqlite(url: file:///tmp/estate.sqlite, busyTimeout: 2.5)")
        #expect(String(reflecting: BackendConfiguration.inMemory) == "PersistenceKit.BackendConfiguration.inMemory")
    }
}
