import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

extension QueryCommand {
    // MARK: - Render

    /// Print the response. If `--json`, dump the whole object; otherwise
    /// extract `result.content[].text` for human-readable output.
    func render(_ obj: [String: Any]) throws {
        if let err = obj["error"] {
            let text = "mootx01 query: tool error: \(err)\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }
        guard let result = obj["result"] else {
            let text = "mootx01 query: no result field in response\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }

        if json {
            if let data = try? JSONSerialization.data(
                withJSONObject: result,
                options: [.prettyPrinted, .withoutEscapingSlashes]
            ) {
                print(String(decoding: data, as: UTF8.self))
            }
        } else {
            printHuman(result)
        }
    }

    // MARK: - Human-readable output

    private func printHuman(_ result: Any) {
        guard let obj = result as? [String: Any],
              let content = obj["content"] as? [[String: Any]] else {
            print(result)
            return
        }
        for item in content {
            if let text = item["text"] as? String {
                print(text)
            } else if let data = try? JSONSerialization.data(
                withJSONObject: item,
                options: [.prettyPrinted]
            ) {
                print(String(decoding: data, as: UTF8.self))
            }
        }
    }
}
