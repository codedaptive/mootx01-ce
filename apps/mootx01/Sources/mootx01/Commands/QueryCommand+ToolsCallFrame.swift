import MootInstallerCore

extension QueryCommand {
    static func toolsCallFrame(verb: String, arguments: [String: Any]) -> String {
        McpOneShot.encodeFrame(id: 2, method: "tools/call", params: [
            "name": "moot_\(verb)",
            "arguments": arguments
        ])
    }
}
