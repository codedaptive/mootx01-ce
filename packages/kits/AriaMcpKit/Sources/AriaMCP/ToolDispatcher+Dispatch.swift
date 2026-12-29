import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

extension ToolDispatcher {
    /// Run the tool named `name` with the JSON `arguments` object.
    /// Returns the MCP `tools/call` result payload as a `JSONValue`
    /// (a `content` array of text blocks plus an `isError` flag).
    /// Throws `JSONRPCError` only for out-of-band conditions (unknown
    /// tool, missing required argument, malformed JSON). Substrate
    /// refusals (`VerbError.notSupportedByEstate`, `.expungeNotConfirmed`)
    /// come back as a result with `isError == true` rather than as a
    /// JSON-RPC error: the call did reach the substrate, the substrate
    /// said no, the client should see why.
    ///
    /// Dispatch: admit via v2 catalog → decode typed request → dispatchV2.
    public func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue {
        try await AriaV2Withheld.$call.withValue(AriaV2WithheldCall()) {
            try await AriaV2ChestDiversity.$call.withValue(AriaV2ChestDiversityCall()) {
                try await AriaV2EventWindow.$call.withValue(AriaV2EventWindowCall()) {
                    try await dispatchWithinCall(name: name, arguments: arguments)
                }
            }
        }
    }

    private func dispatchWithinCall(name: String, arguments: JSONValue) async throws -> JSONValue {
        let decodedArguments = arguments.objectValue
        let args = decodedArguments ?? [:]

        // V2 admits names from its selected catalog before any frozen policy,
        // teachme interception, mode parsing, or session mutation.
        guard decodedArguments != nil else {
            let message = "tools/call arguments must be an object for the active ARIA v2 surface"
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: message,
                data: .object([
                    "code": .string("invalid_argument"),
                    "path": .string(AriaV2InvalidArgument.jsonPath("arguments")),
                    "message": .string(message),
                    "correction": .string("Call moot_monitoring_status with an empty arguments object."),
                ])
            )
        }
        // `memory` is intercepted before the admitsDispatch guard because it stays
        // outside the v2 registry. When the flag is off, we return a soft isError
        // refusal rather than a -32601 throw: Anthropic tool-use clients expect a
        // content result from a named tool call, not a protocol-level error.
        // Frozen posture is evaluated per command,
        // not by tool name, using ToolMutationInventory.frozenReadCommands: `view`
        // proceeds; every other command (and a missing or unknown command) is refused
        // before the adapter runs and before session state records the call.
        if name == "memory" {
            let now = benchClock.now()
            guard ToolProjection.memoryToolEnabled(environment: environment) else {
                return Self.errorResult("memory tool is disabled; run `mootx01 enable memory-tool` to activate it")
            }
            if posture == .frozen {
                let command: String?
                if case .string(let s) = args["command"] { command = s } else { command = nil }
                let readCommands = ToolMutationInventory.frozenReadCommands["memory"] ?? []
                let isReadCommand = command.map { readCommands.contains($0) } ?? false
                if !isReadCommand {
                    return Self.errorResult(
                        EstatePosture.refusalMessage(tool: "memory", command: command))
                }
            }
            // Record the admitted call before running the adapter so the session
            // counter reflects every dispatched memory command (refused commands
            // return above and are not counted).
            await modeSessionState.recordCall(toolName: name, mode: nil)
            return try await runMemoryTool(args, now: now)
        }
        guard ToolProjection.admitsDispatch(name: name, environment: environment) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Unknown tool: \(AriaV2InvalidArgument.echo(name))"
            )
        }

        let modeDeclaration = ariaV2GlobalModeDeclaration(
            toolName: name, arguments: args, environment: environment)

        // Transform phase: run before decode so a hook can remove or inject a key
        // before the strict argument decoder sees the arguments. In production,
        // preDecodeRegistrations holds the mode concern's transform hook (strips the
        // `mode` global modifier, injects sticky recall `answer` for moot_memory_search).
        // Test code that replaces preDecodeRegistrations entirely still works because
        // the field is internal var — the replacement overrides production hooks.
        // Construction fails only on duplicate concern names or positions —
        // programmer errors in the injected list — so try! is appropriate.
        let transformChain = try! AriaV2CallChain(registrations: preDecodeRegistrations)
        let transformOutcome = await transformChain.runTransform(
            toolName: name,
            arguments: .object(args)
        )
        let transformedArgs = transformOutcome.arguments.objectValue ?? args

        let request = try AriaSurfaceDecoder.decode(name: name, arguments: transformedArgs)
        return await dispatchV2(
            request, rawArguments: transformedArgs, modeDeclaration: modeDeclaration)
    }
}
