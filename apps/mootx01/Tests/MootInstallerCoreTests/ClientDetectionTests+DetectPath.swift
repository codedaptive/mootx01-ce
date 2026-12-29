// ClientDetectionTests+DetectPath.swift
//
// MCPClient.detectPath: every supported entry carries its probe path.

import Testing
@testable import MootInstallerCore
import Foundation

extension ClientDetectionTests {

    // MARK: - detectPath population

    @Test("all supported entries have a non-nil detectPath")
    func allEntriesHaveDetectPath() {
        for client in MCPClients.supported {
            #expect(client.detectPath != nil, "expected \(client.id) to have a detectPath")
        }
    }

    @Test("claude-desktop detectPath is /Applications/Claude.app")
    func claudeDesktopDetectPath() throws {
        let client = try requiredClient("claude-desktop")
        #expect(client.detectPath == "/Applications/Claude.app")
    }

    @Test("claude-code detectPath is .claude.json")
    func claudeCodeDetectPath() throws {
        let client = try requiredClient("claude-code")
        #expect(client.detectPath == ".claude.json")
    }

    @Test("cursor detectPath is /Applications/Cursor.app")
    func cursorDetectPath() throws {
        let client = try requiredClient("cursor")
        #expect(client.detectPath == "/Applications/Cursor.app")
    }

    @Test("cline detectPath is .vscode/extensions")
    func clineDetectPath() throws {
        let client = try requiredClient("cline")
        #expect(client.detectPath == ".vscode/extensions")
    }

    @Test("continue detectPath is .continue")
    func continueDetectPath() throws {
        let client = try requiredClient("continue")
        #expect(client.detectPath == ".continue")
    }
}
