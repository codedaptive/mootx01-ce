import Testing
@testable import MootInstallerCore

struct LinkMemberRow: Sendable, CustomTestStringConvertible {
    let label: String
    let names: [String]
    let longLines: [String]
    let expected: String?
    var testDescription: String { label }
}

private let rows: [LinkMemberRow] = [
    LinkMemberRow(
        label: "count mismatch",
        names: ["./a", "./b"],
        longLines: ["-rw-r--r--  0 runner staff 1 Dec  1 10:00 ./a"],
        expected: "tar -tf and tar -tvf listings differ in length (2 names, 1 lines)"),
    LinkMemberRow(
        label: "hard link",
        names: ["./mootx01", "./copy"],
        longLines: [
            "-rwxr-xr-x  0 runner staff 1234 Dec  1 10:00 ./mootx01",
            "hrwxr-xr-x  0 runner staff    0 Dec  1 10:00 ./copy link to ./mootx01",
        ],
        expected: "hard link member: \"./copy\""),
    LinkMemberRow(
        label: "character device",
        names: ["./dev"],
        longLines: ["crw-r--r--  0 root   wheel 1,3 Dec  1 10:00 ./dev"],
        expected: "member is not a file, directory or symlink: \"./dev\""),
    LinkMemberRow(
        label: "fifo",
        names: ["./pipe"],
        longLines: ["prw-r--r--  0 runner staff 0 Dec  1 10:00 ./pipe"],
        expected: "member is not a file, directory or symlink: \"./pipe\""),
    LinkMemberRow(
        label: "symlink without arrow",
        names: ["./lib/a"],
        longLines: ["lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 ./lib/a"],
        expected: "symlink listing does not have exactly one ' -> ': \"./lib/a\""),
    LinkMemberRow(
        label: "symlink with two arrows",
        names: ["./lib/a"],
        longLines: ["lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 ./lib/a -> b -> c"],
        expected: "symlink listing does not have exactly one ' -> ': \"./lib/a\""),
    LinkMemberRow(
        label: "member under a symlink",
        names: ["lib", "lib/x"],
        longLines: [
            "lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 lib -> elsewhere",
            "-rw-r--r--  0 runner staff 5 Dec  1 10:00 lib/x",
        ],
        expected: "member lies under a symlink member: \"lib/x\""),
    LinkMemberRow(
        label: "member under a symlink after normalising and lowercasing",
        names: ["Lib", "./lib//x"],
        longLines: [
            "lrwxr-xr-x  0 runner staff 0 Dec  1 10:00 Lib -> elsewhere",
            "-rw-r--r--  0 runner staff 5 Dec  1 10:00 ./lib//x",
        ],
        expected: "member lies under a symlink member: \"./lib//x\""),
    LinkMemberRow(
        label: "good release",
        names: [
            "./", "./mootx01", "./lib/",
            "./lib/libonnxruntime.dylib", "./lib/libonnxruntime.1.22.0.dylib",
        ],
        longLines: [
            "drwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./",
            "-rwxr-xr-x  0 runner staff    1234 Dec  1 10:00 ./mootx01",
            "drwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./lib/",
            "lrwxr-xr-x  0 runner staff       0 Dec  1 10:00 ./lib/libonnxruntime.dylib -> libonnxruntime.1.22.0.dylib",
            "-rw-r--r--  0 runner staff 5678901 Dec  1 10:00 ./lib/libonnxruntime.1.22.0.dylib",
        ],
        expected: nil),
]

extension ReleaseDownloaderTests {
    @Test(arguments: rows)
    func unsafeLinkMemberReasonRows(_ row: LinkMemberRow) {
        #expect(ReleaseDownloader.unsafeLinkMemberReason(names: row.names, longLines: row.longLines) == row.expected)
    }
}
