// CodexMemoryTests+CodexNativeMemorySettings.swift
//
// CodexNativeMemorySettings: native memory round trip, TOML value reads, disable and
// restore on LF and CRLF configs.
// Part of the Codex memory tests; the suite is declared in CodexMemoryTests.swift.

import Foundation
import Testing
@testable import MootInstallerCore

extension CodexMemoryTests {

    @Test("moot-only settings preserve unrelated TOML and restore only managed keys")
    func nativeMemoryRoundTrip() {
        let original = """
        model = "gpt-5"

        [features]
        memories = true # user choice
        shell_snapshot = true

        [memories]
        generate_memories = true
        max_rollout_chars = 1234

        [other]
        value = "keep"
        """ + "\n"
        let snapshot = CodexNativeMemorySettings.snapshot(in: original)
        let disabled = CodexNativeMemorySettings.disableNativeMemories(in: original)
        #expect(CodexNativeMemorySettings.value(in: disabled, table: "features", key: "memories") == "false")
        #expect(CodexNativeMemorySettings.value(in: disabled, table: "memories", key: "generate_memories") == "false")
        #expect(CodexNativeMemorySettings.value(in: disabled, table: "memories", key: "use_memories") == "false")
        #expect(disabled.contains("shell_snapshot = true"))
        #expect(disabled.contains("max_rollout_chars = 1234"))
        #expect(disabled.contains("value = \"keep\""))

        // A later user edit to an unrelated setting survives disable.
        let edited = disabled.replacingOccurrences(of: "value = \"keep\"", with: "value = \"later\"")
        let restored = CodexNativeMemorySettings.restore(snapshot, in: edited)
        #expect(CodexNativeMemorySettings.value(in: restored, table: "features", key: "memories") == "true # user choice")
        #expect(CodexNativeMemorySettings.value(in: restored, table: "memories", key: "generate_memories") == "true")
        #expect(CodexNativeMemorySettings.value(in: restored, table: "memories", key: "use_memories") == nil)
        #expect(restored.contains("value = \"later\""))
    }

    // CRLF twins of the managed-key reads and writes in CodexNativeMemorySettings.
    // The Rust reference is toml_value_reads_crlf_line in rust/src/commands/codex_memory/tests/toml_value.rs.
    @Test("tomlValueReadsCrlfLine: CodexNativeMemorySettings.value reads features and memories keys from a CRLF config")
    func tomlValueReadsCrlfLine() {
        let text = "[features]\r\nmemories = false\r\n[memories]\r\ngenerate_memories = false\r\nuse_memories = true\r\n"
        #expect(CodexNativeMemorySettings.value(in: text, table: "features", key: "memories") == "false")
        #expect(CodexNativeMemorySettings.value(in: text, table: "memories", key: "generate_memories") == "false")
        #expect(CodexNativeMemorySettings.value(in: text, table: "memories", key: "use_memories") == "true")
    }

    @Test("disableNativeMemoriesCrlfKeepsSingleTable: CRLF disable and restore keep one [features] and one [memories] header")
    func disableNativeMemoriesCrlfKeepsSingleTable() {
        let original = "model = \"gpt-5\"\r\n\r\n[features]\r\nmemories = true\r\n\r\n[memories]\r\ngenerate_memories = true\r\n"
        let snapshot = CodexNativeMemorySettings.snapshot(in: original)
        let disabled = CodexNativeMemorySettings.disableNativeMemories(in: original)
        #expect(headerCount(of: "[features]", in: disabled) == 1, "disable must not add a second [features] header")
        #expect(headerCount(of: "[memories]", in: disabled) == 1, "disable must not add a second [memories] header")
        #expect(CodexNativeMemorySettings.value(in: disabled, table: "features", key: "memories") == "false")
        #expect(CodexNativeMemorySettings.value(in: disabled, table: "memories", key: "generate_memories") == "false")

        let restored = CodexNativeMemorySettings.restore(snapshot, in: disabled)
        #expect(headerCount(of: "[features]", in: restored) == 1, "restore must not duplicate [features]")
        #expect(headerCount(of: "[memories]", in: restored) == 1, "restore must not duplicate [memories]")
        #expect(CodexNativeMemorySettings.value(in: restored, table: "features", key: "memories") == "true")
        #expect(CodexNativeMemorySettings.value(in: restored, table: "memories", key: "generate_memories") == "true")
    }

    // An appended table is preceded by exactly one blank separator line: the
    // trailing blank run of the input is collapsed first, as the TOML table
    // writer in Installer does.
    @Test("disableNativeMemoriesLfCollapsesTrailingBlankLines: LF trailing blank lines collapse to one separator before an appended table")
    func disableNativeMemoriesLfCollapsesTrailingBlankLines() {
        let disabled = CodexNativeMemorySettings.disableNativeMemories(in: "model = \"gpt-5\"\n\n\n")
        #expect(disabled == "model = \"gpt-5\"\n\n[features]\nmemories = false\n\n[memories]\ngenerate_memories = false\nuse_memories = false\n")
    }

    // A CR-only trailing line is blank and collapses with the run; the kept
    // line keeps its CR byte and the appended lines use LF.
    @Test("disableNativeMemoriesCrlfCollapsesTrailingBlankLines: a CR-only trailing blank line collapses like LF before an appended table")
    func disableNativeMemoriesCrlfCollapsesTrailingBlankLines() {
        let disabled = CodexNativeMemorySettings.disableNativeMemories(in: "model = \"gpt-5\"\r\n\r\n")
        #expect(disabled == "model = \"gpt-5\"\r\n\n[features]\nmemories = false\n\n[memories]\ngenerate_memories = false\nuse_memories = false\n")
    }

    private func headerCount(of header: String, in text: String) -> Int {
        text.components(separatedBy: .newlines)
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { $0 == header }
            .count
    }
}
