// convert — the Swift twin of rust/examples/convert.rs: a one-shot plaintext-to-encrypted
// conversion for cross-port conformance runs. Not a product. Nothing ships this binary.
//
// Usage:
//   convert <source> <dest> <key-hex>
//   convert --verify <db> <key-hex>
//
// Exactly three arguments after the program name. When the first is the literal `--verify`, the
// three select verify mode; otherwise they are a conversion. Any other argument count is a usage
// error.
//
// The key is exactly 64 ASCII hex digits, either case: 32 raw bytes (ESTATEENCRYPTION_SPEC E-2).
// The key is checked first, in both modes, before any file is opened or created. The check reads
// the argument's UTF-8 bytes, never its Characters, so one multi-byte character cannot stand for
// two digits. A non-UTF-8 argument fails the same check as any other malformed key. The refusal is
// a fixed line that does not repeat the argument.
//
// Convert mode runs the clone step the product runs (`exportEncryptedCopy`), then prints the
// destination's verification counts. It does not compare those counts with the source, and it does
// not run the product's migrate path: no verify gate, no swap, no daemon handling. Its output lets
// the two ports be compared on the same input.
//
// Verify mode opens an existing estate with the key and prints its counts. It checks that the path
// is an existing regular file before any open, because SQLite would create a missing file. It does
// not change the database's content. On open, SQLite may create and then remove a -wal and -shm
// pair beside a WAL-mode estate.
//
// Exit status: 0 on success. 1 when the export or count fails after a valid key, or when verify
// mode refuses its path; the error's text goes to stderr. 2 on a usage error or a malformed key.
// When the export succeeds and the count then fails, convert mode removes the destination, with its
// -wal, -shm and -journal siblings, before it exits 1, so no unverified ciphertext is left behind.
// A failed export is not followed by that removal: the export's own cleanup covers what it created,
// and a destination it refused is left as it was. The key is never written to stdout or stderr in
// any mode.
//
// Build: `make build-one DIR=packages/libs/EstateEncryption`. Run the tests with
// `make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--filter ConvertCLI"`.

import EstateEncryption
import Foundation

/// The usage line for any argument count other than three. It goes to stderr with a trailing newline.
private let usageLine = "usage: convert <source> <dest> <key-hex> | convert --verify <db> <key-hex>\n"

/// The one stderr line a malformed key produces. It never repeats the argument.
private let keyRefusalLine = "convert: key-hex must be 64 hex digits (0-9, a-f, A-F)\n"

/// The stderr line for `--verify` on a path that is not an existing regular file.
private let verifyMissingLine = "convert: --verify needs an existing database file\n"

/// Exit status for a usage error or a malformed key. It is distinct from `failureExit`, so a refused
/// argument cannot be mistaken for a failed operation.
private let badArgumentExit: Int32 = 2

/// Exit status for an export or verify failure after a valid key, and for a verify path that is not
/// an existing regular file.
private let failureExit: Int32 = 1

/// Convert mode: exports `source` to `dest` under the key, then prints the destination's counts.
/// The key is checked before the export runs, so a malformed key creates nothing. A count that
/// fails after a successful export removes the destination copy, with its -wal, -shm and -journal
/// siblings, before the error is reported: the copy has not been counted, so it is not left where
/// a retry could adopt it. A failed export does not reach that removal.
private func convertMode(source: String, dest: String, keyHex: String) -> Int32 {
    guard let key = decodeKey(keyHex) else {
        writeStderr(keyRefusalLine)
        return badArgumentExit
    }
    do {
        try EstateEncryptionMigrator.exportEncryptedCopy(
            from: URL(fileURLWithPath: source), to: URL(fileURLWithPath: dest), key: key)
    } catch {
        writeStderr("\(error)\n")
        return failureExit
    }
    // The export succeeded, so `dest` is a copy this run created. Only a failure of the count
    // below removes it.
    do {
        // The counts are read through the same key text the export was given, so the printed
        // counts come from the destination as it opens under that key.
        let counts = try EstateEncryptionMigrator.verificationCounts(atPath: dest, keyHex: keyHex)
        writeStdout("\(counts)\n")
        return 0
    } catch {
        EstateEncryptionMigrator.removeDatabase(at: URL(fileURLWithPath: dest))
        writeStderr("\(error)\n")
        return failureExit
    }
}

/// Verify mode: opens the existing estate at `db` with the key and prints its counts. The key is
/// checked first, then the path, and the path check runs before any open so a missing file is never
/// created.
private func verifyMode(db: String, keyHex: String) -> Int32 {
    guard decodeKey(keyHex) != nil else {
        writeStderr(keyRefusalLine)
        return badArgumentExit
    }
    guard isExistingRegularFile(db) else {
        writeStderr(verifyMissingLine)
        return failureExit
    }
    do {
        let counts = try EstateEncryptionMigrator.verificationCounts(atPath: db, keyHex: keyHex)
        writeStdout("\(counts)\n")
        return 0
    } catch {
        writeStderr("\(error)\n")
        return failureExit
    }
}

/// Runs the CLI on `arguments`, the program name already removed, and returns the exit status.
private func runCLI(_ arguments: [String]) -> Int32 {
    guard arguments.count == 3 else {
        writeStderr(usageLine)
        return badArgumentExit
    }
    if arguments[0] == "--verify" {
        return verifyMode(db: arguments[1], keyHex: arguments[2])
    }
    return convertMode(source: arguments[0], dest: arguments[1], keyHex: arguments[2])
}

exit(runCLI(Array(CommandLine.arguments.dropFirst())))
