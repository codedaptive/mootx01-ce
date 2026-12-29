// MultiEstateMountCLI+Expect.swift
//
// The readers and the refusal check the multi-estate mount suites apply to a
// `MultiEstateMountCLI.run` result.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountCLI {

    /// The recorded-mounts section of `status` output: the lines after the
    /// `Recorded mounts:` heading, up to the first blank line. Nil when the heading
    /// is absent.
    static func recordedMountBlock(in stdout: String) -> [String]? {
        let lines = stdout.components(separatedBy: "\n")
        guard let start = lines.firstIndex(of: "Recorded mounts:") else { return nil }
        var block: [String] = []
        for line in lines[(start + 1)...] {
            if line.isEmpty { break }
            block.append(line)
        }
        return block
    }

    /// Assert the refusal contract for `mootx01 serve`: exit 1, nothing on stdout,
    /// exactly `line` plus a newline on stderr, the catalog bytes unchanged, and no
    /// estate opened (the default estate's database and pid marker never appear).
    static func expectServeRefusal(_ run: MultiEstateMountRun, line: String,
                                   in scratch: MultiEstateMountScratch, catalogBefore: Data) throws {
        #expect(!run.timedOut, "the run did not finish: a refusal that did not fire would start the resident daemon")
        #expect(run.exit == 1, "a refusal exits 1")
        #expect(run.stdout == "", "a refusal prints nothing on stdout")
        #expect(run.stderr == line + "\n", "stderr must be exactly the refusal line")
        let after = try scratch.catalogBytes()
        #expect(after == catalogBefore, "serve never writes the catalog")
        let loaded = try scratch.load()
        let defaultRecord = try #require(loaded.records.first)
        #expect(!FileManager.default.fileExists(atPath: defaultRecord.databaseURL.path),
                "a refused serve opens no estate, so the default database is not created")
        #expect(!FileManager.default.fileExists(atPath: defaultRecord.pidURL.path),
                "a refused serve writes no pid marker")
    }
}

#endif
