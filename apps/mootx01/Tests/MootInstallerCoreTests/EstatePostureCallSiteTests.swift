// EstatePostureCallSiteTests.swift
//
// Source-level drift guards over the mootx01 command files, which live in the
// executable target this test target cannot import. The at-rest posture is ONE
// decision in GeniusLocusKit (`EstateOpenPosture`); if a future edit re-inlines
// an estate open in one command, or the two estate-creating commands disagree
// about the `--no-encrypt` flag, these fail.

import Foundation
import Testing

@Suite("Estate posture call sites")
struct EstatePostureCallSiteTests {

    private var commands: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // apps/mootx01
            .appendingPathComponent("Sources/mootx01/Commands")
    }

    @Test("serve, drain and dream resolve their posture through EstateOpenPosture")
    func openersUseTheSharedDecision() throws {
        for name in ["ServeCommand", "DrainCommand", "DreamCommand"] {
            let source = try String(contentsOf: commands.appendingPathComponent("\(name).swift"), encoding: .utf8)
            #expect(source.contains("EstateOpenPosture.resolveWithKeyOrigin(for: estate)"),
                "\(name) must resolve its at-rest posture through the shared decision")
            #expect(!source.contains("EstateOpenPosture.resolve(for:"),
                "\(name) must not keep the retired EstateOpenPosture.resolve(for:) call: a leftover old call fails the gate")
            #expect(source.contains("encryptionConfig:"),
                "\(name) must pass an encryptionConfig — omitting it silently takes the .plaintext default")
        }
    }

    @Test("serve, drain and dream install the bundled model-directory resolver before opening")
    func spanDutyDriversInstallTheResolver() throws {
        // Every command that pays the span-encode duty must let the kit find
        // the bundled encoder model; without the resolver the duty settles at
        // zero paid with its whole debt owed.
        for name in ["ServeCommand", "DrainCommand", "DreamCommand"] {
            let source = try String(contentsOf: commands.appendingPathComponent("\(name).swift"), encoding: .utf8)
            #expect(source.contains("kit.setModelDirectoryResolver("),
                "\(name) must install the model-directory resolver on the kit it opens the estate with")
            #expect(source.contains("BundledModelDirectoryResolver(dataDirectory:"),
                "\(name) must resolve models from the bundled directory, the production resolver")
        }
    }

    @Test("the installer's daemon plist writes the residency out rather than implying it")
    func installerWritesResidency() throws {
        // ADR-030 D4: MOOTX01_RESIDENCY is set where the daemon is defined, at
        // current default, so a later change of default is a diff here.
        let install = try String(contentsOf: commands.appendingPathComponent("InstallCommand.swift"), encoding: .utf8)
        #expect(install.contains("\"MOOTX01_RESIDENCY\": \"ram\""))
    }

    @Test("install and db create expose the same --no-encrypt flag and write no marker")
    func installAndDbCreateShareTheFlag() throws {
        let install = try String(contentsOf: commands.appendingPathComponent("InstallCommand.swift"), encoding: .utf8)
        let db = try String(contentsOf: commands.appendingPathComponent("DbCommand.swift"), encoding: .utf8)
        #expect(install.contains("var noEncrypt: Bool = false"))
        #expect(db.contains("var noEncrypt: Bool = false"))
        #expect(!install.contains("writeEncryptionOptOut"))
        #expect(!db.contains("writeEncryptionOptOut"))
    }
}
