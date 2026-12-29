import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit

// Over 150 lines: one suite for the subject field; the validator tests are here, the import tests are in JsonImportSubjectTests+Import.swift.

// Schema v1.1: optional per-record subject field.
//
// The subject field is optional in the seed file. When present it must be
// non-empty and ≤ DrawerStore.subjectLengthContract (120) chars. On import,
// each record's subject is written via setSubjectRepresentation(import-v1);
// records without a subject enter the estate's subject-debt queue. The
// receipt carries subjectsProvided and subjectsDebt counters.
@Suite("JsonImportBridge schema v1.1 — subject field")
struct JsonImportSubjectTests: JsonImportSeedFileSuite {

    static let estateOwner = "jsonimport-subject-tests"
    static let seedFilePrefix = "jsonimport-subj-"

    // MARK: Validator — subject field

    @Test("valid subject ≤ 120 chars parses and survives to JsonSeedRecord")
    func subjectValidParsed() throws {
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"A valid subject under the limit."}
        ]}
        """)
        #expect(file.records[0].subject == "A valid subject under the limit.")
    }

    @Test("subject absent → record.subject is nil (debt candidate)")
    func subjectAbsentIsNil() throws {
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm"}
        ]}
        """)
        #expect(file.records[0].subject == nil)
    }

    @Test("subject exactly 120 chars passes validation")
    func subjectAtLimit() throws {
        let at120 = String(repeating: "x", count: 120)
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"\(at120)"}
        ]}
        """)
        #expect(file.records[0].subject?.count == 120)
    }

    @Test("subject exceeding 120 chars is a hard error naming the contract")
    func subjectTooLong() {
        let over = String(repeating: "y", count: 121)
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"\(over)"}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for subject exceeding 120 chars")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("subject"), "got: \(message)")
            #expect(message.contains("120"), "got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    @Test("empty subject string is a hard error")
    func subjectEmpty() {
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":""}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for empty subject")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("subject"), "got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    @Test("multiline subject is a hard error (VK-01 Finding 1)")
    func subjectMultilineRejected() {
        // A crafted multiline subject would render verbatim in MCP recall output
        // as trusted compact text — the trimmed-single-line rule blocks it at
        // parse time before any window commit.
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"Line one\\nLine two"}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for multiline subject")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("subject"), "got: \(message)")
            #expect(message.contains("single line"), "got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    @Test("untrimmed subject is a hard error (VK-01 Finding 1)")
    func subjectUntrimmedRejected() {
        // Leading or trailing whitespace would make subjects appear inconsistent
        // in recall output and breaks the intent of the 120-char contract.
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":" leading space"}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for untrimmed subject")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("subject"), "got: \(message)")
            #expect(message.contains("whitespace"), "got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    /// The seedFileInvalid message for a seed that must be rejected. Records an
    /// issue and returns "" when the parse succeeds or throws another error, so
    /// the calling test fails with the cause in its Issue output.
    private func invalidSubjectMessage(_ json: String) -> String {
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid; parse succeeded")
        } catch let VaultKitError.seedFileInvalid(message) {
            return message
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
        return ""
    }

    // A subject can break several rules at once; SubjectRegister reports them
    // in a fixed order and the parse names only the first. " a\nb" is both
    // untrimmed and multiline, and untrimmed is reported first.
    @Test("subject with leading space and embedded newline names the first violation only")
    func subjectFirstViolationNamed() {
        let message = invalidSubjectMessage("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c1","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":" a\\nb"}
        ]}
        """)
        #expect(message.contains("whitespace"), "got: \(message)")
        #expect(!message.contains("single line"),
                "the second violation must not be named; got: \(message)")
    }

    @Test("narrative-frame subject is a hard error naming the frame rule")
    func subjectNarrativeFrameRejected() {
        // "Note: " is a narrative-frame prefix: a subject states the claim, it
        // does not introduce itself.
        let message = invalidSubjectMessage("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c1","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"Note: deploy gate changed."}
        ]}
        """)
        #expect(message.contains("subject"), "got: \(message)")
        #expect(message.contains("narrative-frame"), "got: \(message)")
    }

    @Test("non-string subject is a hard error")
    func subjectNonStringRejected() {
        let message = invalidSubjectMessage("""
        {"format_version":1,"name":"t","records":[
          {"id":"r1","content":"c1","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":5}
        ]}
        """)
        #expect(message.contains("subject is not a string"), "got: \(message)")
    }
}
