import Testing
@testable import PersistenceKitSQLite

@Suite("Volume directory")
struct VolumeDirectoryTests {
    @Test(arguments: [
        (name: "empty path", path: "", expected: Optional<String>.none),
        (name: "in-memory database", path: ":memory:", expected: nil),
        (name: "shared in-memory database", path: ":memory:?cache=shared", expected: nil),
        (name: "bare filename", path: "estate.sqlite", expected: "."),
        (name: "absolute path", path: "/tmp/x/estate.sqlite", expected: "/tmp/x"),
        (name: "file under root", path: "/estate.sqlite", expected: "/"),
        (name: "relative path", path: "rel/dir/estate.sqlite", expected: "rel/dir"),
        (name: "root", path: "/", expected: nil),
        (name: "inner dot", path: "/a/./b", expected: "/a"),
        (name: "trailing dot slash", path: "x/./", expected: "."),
        (name: "double slash", path: "a//b", expected: "a"),
        (name: "leading dot", path: "./estate.sqlite", expected: "."),
    ])
    func volumeDirectory(_ row: (name: String, path: String, expected: String?)) {
        #expect(SQLiteBackend.volumeDirectory(forDatabaseAt: row.path) == row.expected)
    }
}
