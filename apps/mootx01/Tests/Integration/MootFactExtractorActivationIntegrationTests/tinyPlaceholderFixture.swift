#if os(macOS) && canImport(CoreAI)
import Foundation

func tinyPlaceholderFixture(in root: URL) throws {
    let asset = root.appendingPathComponent("tiny.aimodel")
    try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
    try Data((0..<32).map { _ in UInt8.random(in: .min ... .max) })
        .write(to: asset.appendingPathComponent("main.hash"))
    try Data(#"{"model":{"vocab":{"a":0},"merges":[]}}"#.utf8)
        .write(to: root.appendingPathComponent("tokenizer.json"))
}
#endif
