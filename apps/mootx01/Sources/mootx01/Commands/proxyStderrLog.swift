// proxyStderrLog.swift
//
// proxyStderrLog: the proxy's diagnostic line on stderr.

#if os(macOS)
import Foundation
import ArgumentParser
import MootInstallerCore

/// Write a diagnostic line to stderr. stdout is reserved for JSON-RPC frames
/// (ARIA_MCP_SPEC §5), so all ProxyCommand diagnostics go to stderr.
func proxyStderrLog(_ message: String) {
    let text = "\(message)\n"
    Mootx01Output.standardError(text) { try? FileHandle.standardError.write(contentsOf: Data(text.utf8)); return true }
}

#endif
