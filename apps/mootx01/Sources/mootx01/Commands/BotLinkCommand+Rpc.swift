// BotLinkCommand+Rpc.swift
//
// `mootx01 botlink rpc`: one raw JSON-RPC frame in, one out.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension BotLinkCommand {
    /// `botlink rpc` — the escape hatch: one JSON-RPC frame in, one out.
    struct Rpc: AsyncParsableCommand {
        static let configuration = CommandConfiguration(
            commandName: "rpc",
            abstract: "Forward one raw JSON-RPC frame (argument or stdin) and print the response frame."
        )

        @OptionGroup var options: BotLinkOptions

        @Argument(help: "The JSON-RPC frame. Omitted: the frame is read from stdin to EOF.")
        var frame: String?

        func run() async throws {
            let rawFrame: String
            if let frame {
                rawFrame = frame
            } else {
                // Read stdin under a hard byte cap — the
                // cloud agent pipes the frame in, and an unbounded read lets
                // a large or never-terminating producer exhaust local
                // memory. The bounded read lives in the engine so it is
                // testable; nil means the producer went over the cap.
                guard let bounded = try BotLink.readBoundedFrame(
                    from: FileHandle.standardInput
                ) else {
                    try BotLinkWiring.emit(BotLinkOutcome(
                        stdoutJSON: [
                            "ok": false,
                            "error": "rpc frame from stdin exceeds the \(BotLink.maxStdinFrameBytes) byte limit",
                        ],
                        exitCode: 64
                    ))
                    return
                }
                rawFrame = bounded
            }
            let transport = try BotLinkWiring.transport(options: options)
            try BotLinkWiring.emit(await BotLink.rpc(frame: rawFrame, transport: transport))
        }
    }
}
