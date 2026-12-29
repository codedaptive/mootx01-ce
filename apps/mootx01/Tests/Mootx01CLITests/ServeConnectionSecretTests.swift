#if os(macOS)
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Serve connection secret")
struct ServeConnectionSecretTests {
    @Test(arguments: [
        ("in-memory PostgreSQL", .postgresql(connectionString: "postgres://moot@db.example/estate"), true, nil),
        ("in-memory SQLite", .sqlite, true, nil),
        ("on-disk PostgreSQL", .postgresql(connectionString: "postgres://moot@db.example/estate"), false, "postgres://moot@db.example/estate"),
        ("on-disk SQLite", .sqlite, false, nil),
    ] as [(String, EstateBackend, Bool, String?)])
    func connectionSecret(name: String, backend: EstateBackend, inMemory: Bool, expected: String?) {
        #expect(ServeCommand.connectionSecret(for: backend, inMemory: inMemory) == expected, "\(name)")
    }
}
#endif
