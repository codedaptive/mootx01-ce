// BenchClockSchemaSurfaceTests.swift: MOOT_BENCH_EPOCH_NOW appears in no tool description or inputSchema.
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

// MARK: - C. Schema surface — env var must NOT appear in tool schemas

@Suite("BenchClock — schema surface isolation")
struct BenchClockSchemaSurfaceTests {

    /// MOOT_BENCH_EPOCH_NOW must not appear in any tool's description or inputSchema.
    /// The env var is an internal measurement seam — leaking it into the MCP schema
    /// would expose implementation details to MCP clients.
    @Test func benchEpochEnvKeyNotInToolSchemas() throws {
        // Use empty environment to bypass vault/memory gating and check all tools.
        let tools = ToolProjection.tools(environment: [:])

        for tool in tools {
            #expect(
                !tool.description.contains(BenchClock.envKey),
                "tool \(tool.name) description must not mention \(BenchClock.envKey)"
            )
            // Encode the inputSchema to JSON text for substring search.
            let schemaText: String
            if let data = try? tool.inputSchema.encoded(),
               let s = String(data: data, encoding: .utf8) {
                schemaText = s
            } else {
                schemaText = ""
            }
            #expect(
                !schemaText.contains(BenchClock.envKey),
                "tool \(tool.name) inputSchema must not mention \(BenchClock.envKey)"
            )
        }
    }
}
