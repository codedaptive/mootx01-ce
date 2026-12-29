import AriaMCP
import Foundation

extension AriaMCPMain {
    static func listenStdio(
        dispatcher: ARIA_MCPDispatcher, input: FileHandle = .standardInput,
        output: FileHandle = .standardOutput, log: @Sendable (String) -> Void
    ) async {
        let server = StdioServer(dispatcher: dispatcher)
        log("ARIA_MCP ready (\(dispatcher.tools.count) tools, stdio transport)")
        await server.run(input: input, output: output)
        log("ARIA_MCP exiting (stdin closed)")
    }
}
