import Testing
@testable import aria_mcp

/// The `aria-mcp` command line: what it accepts, what it refuses, and with
/// which exit code.
///
/// Argument parsing needs no catalog and no estate, so these stay hermetic:
/// nothing here touches the machine's `estatecatalog.json`.
@Suite("aria-mcp arguments")
struct AriaMCPArgumentsTests {

    @Test func noArgumentsSelectsTheActiveEstate() throws {
        let parsed = try AriaMCPMain.Arguments([])
        #expect(parsed.db == nil)
        #expect(!parsed.inMemory)
        #expect(!parsed.help)
    }

    @Test func dbTakesARegisteredName() throws {
        let parsed = try AriaMCPMain.Arguments(["--db", "work"])
        #expect(parsed.db == "work")
        #expect(!parsed.inMemory)
    }

    @Test func dbTakesADirectoryAndName() throws {
        let parsed = try AriaMCPMain.Arguments(["--db", "/tmp/scratch/bench"])
        #expect(parsed.db == "/tmp/scratch/bench")
    }

    @Test func inMemoryComposesWithDB() throws {
        let parsed = try AriaMCPMain.Arguments(["--db", "/tmp/scratch/bench", "--in-memory"])
        #expect(parsed.db == "/tmp/scratch/bench")
        #expect(parsed.inMemory)
    }

    @Test func helpIsAcceptedInBothSpellings() throws {
        #expect(try AriaMCPMain.Arguments(["--help"]).help)
        #expect(try AriaMCPMain.Arguments(["-h"]).help)
    }

    @Test func dbWithoutAValueIsRefused() {
        #expect(throws: AriaMCPMain.Arguments.UsageError("--db requires a value")) {
            _ = try AriaMCPMain.Arguments(["--db"])
        }
    }

    @Test func dbFollowedByAFlagIsRefused() {
        // Without this guard `--db --in-memory` names an estate "--in-memory".
        #expect(throws: AriaMCPMain.Arguments.UsageError(
            "--db requires an estate name, got the flag '--in-memory'")) {
            _ = try AriaMCPMain.Arguments(["--db", "--in-memory"])
        }
    }

    @Test func repeatedDBIsRefused() {
        #expect(throws: AriaMCPMain.Arguments.UsageError("--db given twice")) {
            _ = try AriaMCPMain.Arguments(["--db", "a", "--db", "b"])
        }
    }

    @Test func anUnknownArgumentIsRefused() {
        // `--frozen` and `--http` are `mootx01 serve` flags; aria-mcp has neither.
        #expect(throws: AriaMCPMain.Arguments.UsageError("unexpected argument '--frozen'")) {
            _ = try AriaMCPMain.Arguments(["--frozen"])
        }
    }

    /// INTERFACE §2.2: help does not hide an unknown argument.
    /// Catches returning as soon as `--help` is parsed.
    @Test func helpDoesNotShortCircuitAnUnknownArgument() {
        #expect(throws: AriaMCPMain.Arguments.UsageError("unexpected argument '--bogus'")) {
            _ = try AriaMCPMain.Arguments(["--help", "--bogus"])
        }
    }

    /// INTERFACE §2.2: a repeated `--db` is refused before looking for its value.
    /// Catches checking for a missing value before checking for repetition.
    @Test func repeatedDBIsCheckedBeforeTheMissingValue() {
        #expect(throws: AriaMCPMain.Arguments.UsageError("--db given twice")) {
            _ = try AriaMCPMain.Arguments(["--db", "a", "--db"])
        }
    }

    /// INTERFACE §2.1: `--in-memory` composes with `--db` in either order.
    /// Catches rejecting `--db` after `--in-memory`.
    @Test func inMemoryComposesWithDBInEitherOrder() throws {
        for arguments in [["--in-memory", "--db", "/tmp/scratch/bench"],
                          ["--db", "/tmp/scratch/bench", "--in-memory"]] {
            let parsed = try AriaMCPMain.Arguments(arguments)
            #expect(parsed.db == "/tmp/scratch/bench")
            #expect(parsed.inMemory)
        }
    }

    @Test func usageExitCodeIsOne() {
        #expect(AriaMCPMain.Arguments.usageExitCode == 1)
    }
}
