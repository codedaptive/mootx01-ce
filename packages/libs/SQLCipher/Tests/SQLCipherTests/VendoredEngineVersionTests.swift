import Testing

@Suite("Vendored engine version")
struct VendoredEngineVersionTests {

    static let rows: [Row] = [
        Row(
            name: "multi-token value joins with one space",
            header: goodHeader,
            amalgamation: "#define CIPHER_VERSION_NUMBER 4.21.0\n#define CIPHER_VERSION_BUILD   community \t edition\n",
            expected: .success(VendoredEngineVersion(
                sqliteVersion: "3.54.1", sqliteVersionNumber: 3054001,
                cipherVersion: "4.21.0 community edition"))),
        Row(
            name: "quoted SQLITE_VERSION is trimmed",
            header: goodHeader,
            amalgamation: goodAmalgamation,
            expected: .success(VendoredEngineVersion(
                sqliteVersion: "3.54.1", sqliteVersionNumber: 3054001,
                cipherVersion: "4.21.0 community"))),
        Row(
            name: "missing CIPHER define names the amalgamation",
            header: goodHeader,
            amalgamation: "#define CIPHER_VERSION_NUMBER 4.21.0\n",
            expected: .failure(.missingDefine(name: "CIPHER_VERSION_BUILD", file: "/a/sqlite3.c"))),
        Row(
            name: "missing header define names the header",
            header: "#define SQLITE_VERSION_NUMBER 3054001\n",
            amalgamation: goodAmalgamation,
            expected: .failure(.missingDefine(name: "SQLITE_VERSION", file: "/h/sqlite3.h"))),
        Row(
            name: "number with a trailing letter is not an Int32",
            header: "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 3054001x\n",
            amalgamation: goodAmalgamation,
            expected: .failure(.notAnInt32(
                name: "SQLITE_VERSION_NUMBER", value: "3054001x", file: "/h/sqlite3.h"))),
        Row(
            name: "number past Int32 is not an Int32",
            header: "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 99999999999\n",
            amalgamation: goodAmalgamation,
            expected: .failure(.notAnInt32(
                name: "SQLITE_VERSION_NUMBER", value: "99999999999", file: "/h/sqlite3.h"))),
        Row(
            name: "first matching line wins",
            header: "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION \"9.9.9\"\n"
                + "#define SQLITE_VERSION_NUMBER 3054001\n",
            amalgamation: goodAmalgamation,
            expected: .success(VendoredEngineVersion(
                sqliteVersion: "3.54.1", sqliteVersionNumber: 3054001,
                cipherVersion: "4.21.0 community"))),
        Row(
            name: "a define with no value and an indented define are skipped",
            header: "#define SQLITE_VERSION\n  #define SQLITE_VERSION \"9\"\n"
                + "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 3054001\n",
            amalgamation: goodAmalgamation,
            expected: .success(VendoredEngineVersion(
                sqliteVersion: "3.54.1", sqliteVersionNumber: 3054001,
                cipherVersion: "4.21.0 community"))),
        Row(
            name: "two faults: missing SQLITE_VERSION and a bad number",
            header: "#define SQLITE_VERSION_NUMBER 3054001x\n",
            amalgamation: goodAmalgamation,
            expected: .failure(.notAnInt32(
                name: "SQLITE_VERSION_NUMBER", value: "3054001x", file: "/h/sqlite3.h"))),
        Row(
            name: "two faults: missing SQLITE_VERSION and missing CIPHER_VERSION_BUILD",
            header: "#define SQLITE_VERSION_NUMBER 3054001\n",
            amalgamation: "#define CIPHER_VERSION_NUMBER 4.21.0\n",
            expected: .failure(.missingDefine(name: "CIPHER_VERSION_BUILD", file: "/a/sqlite3.c"))),
    ]

    @Test(arguments: rows)
    func theTextInitializerReadsTheDefines(_ row: Row) throws {
        let actual: Result<VendoredEngineVersion, VendoredEngineVersion.LoadError>
        do {
            actual = .success(try VendoredEngineVersion(
                header: row.header, headerPath: "/h/sqlite3.h",
                amalgamation: row.amalgamation, amalgamationPath: "/a/sqlite3.c"))
        } catch let error as VendoredEngineVersion.LoadError {
            actual = .failure(error)
        }
        #expect(actual == row.expected)
    }
}
