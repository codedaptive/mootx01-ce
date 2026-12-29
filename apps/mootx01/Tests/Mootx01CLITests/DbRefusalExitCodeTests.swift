// DbRefusalExitCodeTests.swift
//
// Exit code and printed text of the `db` refusals that name a state the owner
// must change: an estate already registered, a path that needs --no-encrypt, a
// directory already in the way, a directory with no manifest, an unregistered
// name, a path given where a registered name is required. Each one is a single
// line, so it exits 1 and prints `Error: <text>` with no usage text. A
// `ValidationError` would exit 64 (EX_USAGE) and print the usage block after the
// line, so each test asserts both the exit code and the full printed text.
//
// The sites, by the text they print. The create lines are thrown in
// `DbCreateCommand+performCreate.swift`, register in `DbRegisterCommand.swift`,
// unregister in `DbUnregisterCommand.swift` and open in `DbCommand.swift`:
//   create     an estate named '<n>' is already registered
//   create     '<dir>' would be an unregistered estate, and only a registered estate can be encrypted
//   create     '<dir>' already exists; delete it or choose another name
//   create     could not prepare estate '<n>': <err>. Nothing was created. ...
//              could not prepare estate '<n>': <err>. Cleanup did not finish: <remaining>
//   register   no estate at <dir>: its estate.json is missing
//   unregister no estate named '<n>' is registered. Run `mootx01 db list`.
//   open       `db open` takes a registered name; register '<v>' first ...
//   open       no estate named '<n>' is registered. Run `mootx01 db list`.
//
// `create` is driven through `DbCreateCommand.performCreate`, as DbCreateOrderTests
// does: `run()` reaches the real Keychain on the encrypted path, and the stub key
// providers here must stand in for it. `register`, `unregister` and `open` run
// through `Mootx01.parseAsRoot` and `run()` in this process, as the db-command tests in
// MultiEstateMountDbTests.swift do (through MultiEstateMountCLI.swift), so the
// thrown error is the one `main` would turn into an exit code.
//
// Every catalog write goes to a scratch catalog: the configuration directory is
// redirected to a temporary directory, the user's catalog is never read or written,
// and each test re-checks that the catalog file is the scratch one before a step
// that writes it.
//
// Nested inside `DrainClosesEstateTests`: the configuration redirect is one
// process-wide value, and that suite's `.serialized` trait is recursive, so this
// suite never overlaps another suite that swaps it (see DbDeleteAuthenticationTests.swift).
//
// The fixtures are in DbRefusalExitCodeTests+Fixtures.swift; the create,
// register/unregister/open and registered-first tests in the +Create,
// +RegisterUnregisterOpen and +RegisteredFirst files beside this one.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("db refusals exit 1 with one line and no usage text", .serialized)
struct DbRefusalExitCodeTests {

    @Test("delete checks unknown, default, active and mounted names in order on every platform")
    func deleteRefuseUndeletableChecksCatalogBeforeAuthentication() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before registration")

        #expect(throws: DbRefusal("no estate named 'ghost' is registered. Run `mootx01 db list`.")) {
            _ = try DbDeleteCommand.refuseUndeletable(name: "ghost", catalog: scratch.catalog)
        }
        // `default` is also active and mounted, so its own refusal must win.
        #expect(throws: DbRefusal("cannot delete 'default' (use uninstall --purge).")) {
            _ = try DbDeleteCommand.refuseUndeletable(name: "default", catalog: scratch.catalog)
        }

        try scratch.catalog.register(name: "active", directory: scratch.directory("estates/active"))
        try scratch.catalog.activate(name: "active")
        // Every active estate is mounted, so the active refusal must win.
        #expect(throws: DbRefusal("'active' is the active estate; run `mootx01 db open <other>` first.")) {
            _ = try DbDeleteCommand.refuseUndeletable(name: "active", catalog: scratch.catalog)
        }

        try scratch.catalog.register(name: "mounted", directory: scratch.directory("estates/mounted"))
        try scratch.catalog.mount(name: "mounted")
        #expect(throws: DbRefusal("'mounted' is mounted; run `mootx01 db unmount mounted` first.")) {
            _ = try DbDeleteCommand.refuseUndeletable(name: "mounted", catalog: scratch.catalog)
        }

        let deletable = EstateRecord(name: "deletable", directory: scratch.directory("estates/deletable"))
        try scratch.catalog.register(name: deletable.name, directory: deletable.directory)
        let unchanged = scratch.catalog
        #expect(try DbDeleteCommand.refuseUndeletable(name: deletable.name, catalog: scratch.catalog) == deletable)
        #expect(scratch.catalog == unchanged, "the checks do not change the catalog")
        #expect(!FileManager.default.fileExists(atPath: deletable.directory.path),
                "the checks return catalog metadata without opening or creating the estate directory")
    }
}
}
#endif
