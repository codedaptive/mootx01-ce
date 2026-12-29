import Foundation
import OSLog

// Stays whole past 150 lines: its members share the class's private state; a split would widen access (small-files rule 3).

// BridgeServer.swift — the bridging MCP memory server.
//
// An AI client launches this process as its single memory MCP server, pointing
// its stdio MCP transport here instead of at MemPalace or mootx01 directly. The
// bridge then:
//
//   1. initialize — handshakes BOTH backends at startup (done in startBackend.swift
//      before the loop), so the first write reaches two live, initialized
//      servers.
//
//   2. tools/list — returns the PRIMARY backend's tool list, PLUS two
//      bridge-owned tools injected into the list:
//        - bridge_set_primary { backend: string } — flip which backend is primary
//          (reads + returned response) mid-session, effective immediately.
//        - bridge_status — report the primary and secondary, per-series latency, and one
//          lifetime count of secondary write failures.
//
//   3. WRITE-classified tools/call — forward to the primary verbatim (its
//      response, id-preserving, returns to the client) AND translate the call
//      through the secondary's verbMap and fire it at the secondary. The
//      secondary's response is NOT returned; a secondary FAILURE is counted and
//      swallowed so the client never sees it (backend-failure isolation).
//
//   4. READ-classified calls (query) and ANY unclassifiable tool call — go to the
//      PRIMARY only, verbatim, id-preserving. Unclassifiable calls are NOT
//      blind-fanned to the secondary (classify-then-translate contract):
//      only calls we can classify and translate are mirrored.
//
//   5. bridge-owned calls (bridge_set_primary, bridge_status) — handled entirely inside
//      the bridge; they never touch a backend transport. bridge_set_primary swaps
//      which backend serves reads and whose response is returned, effective on
//      the very next call.
//
//   6. notifications — a VALID JSON-RPC envelope with no id is forwarded to BOTH
//      backends, no response awaited.
//
//   7. unreadable frames — a line that is not valid JSON, or that is valid JSON
//      but not a JSON-RPC envelope, is REJECTED here: the client receives a
//      JSON-RPC error (parseError -32700 / invalidRequest -32600, null id) and
//      NO backend ever sees the line. The bridge is the boundary; a frame it
//      cannot read is a frame the backends should never receive. Forwarding one
//      as a notification would leave the backend's own parseError response
//      unread on its stdout, and the next sendAndReceive would consume that
//      stale error instead of its own result — skewing every response from then
//      on until the process restarts.
//
// SAFETY (dual-write rule): a WRITE is mirrored to the secondary as a re-issued
// call. The mirror is sent after the primary has replied and is awaited before
// the next client line is read. That is the whole point of the bridge: the AI's
// memory lands in MemPalace AND mootx01, one after the other. Both backends MUST
// therefore be writable targets the operator intends to populate. For tests this
// means scratch backends only (mempalace --palace /tmp/...; mootx01 serve --db
// /tmp/.../scratch).

/// The bridging MCP server. A `final class` (not a struct) because the primary
/// pointer is mutable session state that the bridge_set_primary handler flips in
/// place, and the run loop is the single owner — there is no concurrent mutation
/// of the primary index (the loop reads one client line at a time, fully handles
/// it, then reads the next).
final class BridgeServer {
    /// The two backends, indexed 0 and 1. Fixed for the session; only which one
    /// is `primaryIndex` changes.
    private let backends: [BridgeBackend]
    /// Index into `backends` of the current primary — the backend that serves
    /// reads and whose response is returned to the client. Flipped by
    /// bridge_set_primary. Starts from config.
    private var primaryIndex: Int

    private let stats: BridgeStats

    /// Running counter for fresh secondary-request ids. Starts at 1 and
    /// increments per fan-out so ids on the secondary transport are disjoint from
    /// the client's id space and never collide with a forwarded primary id.
    private var nextSecondaryID: Int = 1

    /// Receives one line for each notification a backend could not take; the client session
    /// survives that. Mirror failures are only counted in the stats, never sent here. The
    /// default writes the line to standard error. The seam lets a test read the lines.
    private let diagnostics: @Sendable (String) -> Void

    /// Logger for backend notification failures. Subsystem and category follow the house
    /// OSLog convention: subsystem `com.mootx01.kit`, category set to the module name.
    private static let logger = Logger(subsystem: "com.mootx01.kit", category: "moot-bridge")

    init(backends: [BridgeBackend], primaryIndex: Int, stats: BridgeStats,
         diagnostics: @escaping @Sendable (String) -> Void = BridgeServer.writeToStandardError) {
        precondition(backends.count == 2, "bridge requires exactly two backends")
        precondition(primaryIndex == 0 || primaryIndex == 1, "primaryIndex must be 0 or 1")
        self.backends = backends
        self.primaryIndex = primaryIndex
        self.stats = stats
        self.diagnostics = diagnostics
    }

    /// The default diagnostics sink: one line on standard error.
    static func writeToStandardError(_ line: String) {
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }

    private var primary: BridgeBackend { backends[primaryIndex] }
    private var secondary: BridgeBackend { backends[1 - primaryIndex] }

    // MARK: - Run loop

    /// Runs the bridge until the client closes our stdin (EOF). Reads client
    /// JSON-RPC lines from `clientIn`, handles each, and writes responses to
    /// `clientOut`. Returns when the client disconnects.
    func run(clientIn: FileHandle, clientOut: FileHandle) async throws {
        var buffer = Data()
        while true {
            guard let frame = try await Self.nextLine(from: clientIn, buffer: &buffer) else {
                break  // client closed stdin → shut down
            }
            switch frame {
            case .line(let line):
                try await handleClientMessage(line, clientOut: clientOut)
            case .overCap:
                writeProtocolError(code: Self.parseErrorCode,
                                   message: "client frame exceeds 4 MiB", to: clientOut)
            }
        }
    }

    /// Handles one client message end to end.
    ///
    /// The three-way split is the whole point: reject / notify / request. A frame
    /// the bridge cannot read is answered here and forwarded nowhere, so a
    /// backend never has to reply to garbage the bridge would then fail to read
    /// back off its stdout.
    private func handleClientMessage(_ line: Data, clientOut: FileHandle) async throws {
        switch Self.classifyFrame(line) {
        case .reject(let code, let message):
            // Rejected at the boundary: the client gets a JSON-RPC error and NO
            // backend sees the line. Draining a backend's stdout after the fact
            // would race legitimate traffic and would still have let the
            // malformed frame through, so the refusal happens before any write.
            writeProtocolError(code: code, message: message, to: clientOut)

        case .notification:
            // A valid notification has no id, so no response is owed. It goes to BOTH
            // backends so each stays in step with the client, for example on
            // `notifications/initialized`. A backend that cannot take it is reported, and
            // the other backend still receives it.
            let primaryTransport = primary.transport
            let secondaryTransport = secondary.transport
            do {
                try await primaryTransport.sendNotification(line)
            } catch {
                reportNotificationFailure(backend: primary.name, error: error)
            }
            do {
                try await secondaryTransport.sendNotification(line)
            } catch {
                reportNotificationFailure(backend: secondary.name, error: error)
            }

        case .request(let parsed, let method, let idValue):
            switch method {
            case "tools/list":
                try await handleToolsList(line: line, clientID: idValue, clientOut: clientOut)
            case "tools/call":
                let toolName = parsed["params"]?["name"]?.stringValue ?? ""
                if toolName == Self.setPrimaryToolName {
                    try await handleSetPrimary(parsed: parsed, clientID: idValue, clientOut: clientOut)
                } else if toolName == Self.statusToolName {
                    try await handleStatus(clientID: idValue, clientOut: clientOut)
                } else {
                    try await handleToolCall(line: line, parsed: parsed, toolName: toolName,
                                             clientID: idValue, clientOut: clientOut)
                }
            default:
                // initialize and any other id-bearing method: forward to primary
                // verbatim, return its response. (Both backends are already
                // initialized at startup; re-forwarding initialize to the primary
                // is harmless and keeps the client's view consistent.)
                try await forwardToPrimary(line: line, method: method,
                                           clientID: idValue, clientOut: clientOut)
            }
        }
    }

    /// Reports a notification that one backend could not take. A notification has no
    /// response, so the failure goes to the diagnostics sink and to OSLog, and the
    /// client session continues.
    private func reportNotificationFailure(backend name: String, error: Error) {
        let detail = "\(error)"
        diagnostics("[bridge] notification to \(name) failed: \(detail)")
        Self.logger.error("notification to \(name, privacy: .public) failed: \(detail, privacy: .public)")
    }

    // MARK: - tools/list (inject bridge-owned tools)

    /// Forwards tools/list to the primary, then injects the two bridge-owned tools
    /// into the returned tool array before relaying to the client. The client
    /// thus sees the primary's real tools PLUS bridge_set_primary and bridge_status.
    ///
    /// The splice edits only `result.tools`; the client's id is also needed to report an
    /// oversized primary reply, which is discarded before it can supply a trustworthy id.
    private func handleToolsList(line: Data, clientID: JSONValue, clientOut: FileHandle) async throws {
        let primaryBackend = primary
        let start = DispatchTime.now()
        let response: Data
        do {
            response = try await primaryBackend.transport.sendAndReceive(line)
        } catch let error as RawMCPBackend.ReplyTooLarge {
            writeBackendReplyError(error, clientID: clientID, to: clientOut)
            return
        }
        await stats.recordLatency(Self.elapsedSeconds(since: start),
                                  label: "\(primaryBackend.name).tools/list")

        // Decode, splice the bridge tools into result.tools, re-encode. If anything
        // about the shape is unexpected, fall back to relaying the primary's
        // response verbatim so we never break the client's tools/list.
        guard var root = (try? JSONDecoder().decode(JSONValue.self, from: response))?.objectValue,
              let result = root["result"]?.objectValue,
              var tools = result["tools"]?.arrayValue else {
            writeLine(response, to: clientOut)
            return
        }
        tools.append(Self.bridgeSetPrimaryToolSchema())
        tools.append(Self.bridgeStatusToolSchema())
        var newResult = result
        newResult["tools"] = .array(tools)
        root["result"] = .object(newResult)
        let spliced = (try? JSONEncoder().encode(JSONValue.object(root))) ?? response
        writeLine(spliced, to: clientOut)
    }

    // MARK: - tools/call (write fan-out / read passthrough)

    /// Handles a backend tools/call: forward to the primary (response returned to
    /// the client), and — only for WRITE-classified calls — translate and fan the
    /// call out to the secondary too.
    private func handleToolCall(line: Data, parsed: JSONValue, toolName: String,
                                clientID: JSONValue, clientOut: FileHandle) async throws {
        let primaryBackend = primary
        let secondaryBackend = secondary

        // Always forward to the primary verbatim and time it; return its response
        // to the client id-preserving. This covers reads, writes, and any
        // unclassifiable tool the primary exposes.
        let start = DispatchTime.now()
        let response: Data
        do {
            response = try await primaryBackend.transport.sendAndReceive(line)
        } catch let error as RawMCPBackend.ReplyTooLarge {
            writeBackendReplyError(error, clientID: clientID, to: clientOut)
            // A discarded primary reply cannot confirm the write, so do not mirror it.
            return
        }
        await stats.recordLatency(Self.elapsedSeconds(since: start),
                                  label: "\(primaryBackend.name).tools/call")
        writeLine(response, to: clientOut)

        // Classify the call against the PRIMARY's verbMap (the primary is the
        // backend the client is actually driving, so its verbMap names the call).
        guard let callType = Self.classifyCall(toolName: toolName,
                                               verbMap: primaryBackend.verbMap) else {
            return  // unclassifiable: primary-only, no secondary fan-out
        }

        // Only WRITE calls fan out to the secondary. A read is served from the
        // primary alone — fanning a read out would do nothing useful (its result
        // is discarded) and would double the read load.
        guard callType == .write else { return }

        // Translate the write through the secondary's verbMap and fire it. A
        // secondary failure is counted and swallowed — it never reaches the
        // client (backend-failure isolation).
        let freshID = nextSecondaryID
        nextSecondaryID += 1
        guard let translated = Self.translateCall(
            clientParsed: parsed,
            callType: callType,
            primaryVerbMap: primaryBackend.verbMap,
            secondaryVerbMap: secondaryBackend.verbMap,
            freshID: freshID
        ) else {
            // Could not extract the content to mirror — count as a failure so the
            // stats stay honest about the data gap, but never surface it.
            await stats.recordSecondaryFailure()
            return
        }

        let mirrorStart = DispatchTime.now()
        do {
            let response = try await secondaryBackend.transport.sendAndReceive(translated)
            // A backend that answered with a JSON-RPC error or an `isError` tool
            // result did NOT store the write. Count it as a secondary failure,
            // not as a completed mirror, so the stats never report a data gap
            // as success.
            if Self.isFailedToolResponse(response) {
                await stats.recordSecondaryFailure()
            } else if Self.confirmsWrite(response, format: secondaryBackend.verbMap.resultFormat) {
                await stats.recordLatency(Self.elapsedSeconds(since: mirrorStart),
                                          label: "\(secondaryBackend.name).tools/call.mirror")
            } else {
                // Write confirmation (SPEC § 5 B-6): a reply that does not prove the write was
                // stored is a mirror failure, counted with no mirror latency. It is read in
                // the secondary's own resultFormat. The client's reply is already written and
                // is unaffected; nothing is retried.
                await stats.recordSecondaryFailure()
            }
        } catch {
            await stats.recordSecondaryFailure()
        }
    }

    /// Forwards an arbitrary id-bearing method (e.g. initialize) to the primary
    /// verbatim and relays its response to the client.
    private func forwardToPrimary(line: Data, method: String,
                                  clientID: JSONValue, clientOut: FileHandle) async throws {
        let primaryBackend = primary
        let start = DispatchTime.now()
        let response: Data
        do {
            response = try await primaryBackend.transport.sendAndReceive(line)
        } catch let error as RawMCPBackend.ReplyTooLarge {
            writeBackendReplyError(error, clientID: clientID, to: clientOut)
            return
        }
        await stats.recordLatency(Self.elapsedSeconds(since: start),
                                  label: "\(primaryBackend.name).\(method)")
        writeLine(response, to: clientOut)
    }

    // MARK: - Bridge-owned tools

    /// Handles bridge_set_primary { backend: string }. Flips which backend is
    /// primary, effective immediately (the next client call reads from the new
    /// primary). Responds with a confirmation result. An unknown backend name is
    /// returned as a tool-result error (isError: true) rather than a JSON-RPC
    /// protocol error, so the client gets a clean, actionable message.
    private func handleSetPrimary(parsed: JSONValue, clientID: JSONValue,
                                  clientOut: FileHandle) async throws {
        let requested = parsed["params"]?["arguments"]?["backend"]?.stringValue
        guard let requested else {
            writeToolError(clientID: clientID,
                           message: "bridge_set_primary requires a `backend` string argument",
                           to: clientOut)
            return
        }
        guard let newIndex = backends.firstIndex(where: { $0.name == requested }) else {
            let names = backends.map(\.name).joined(separator: ", ")
            writeToolError(clientID: clientID,
                           message: "bridge_set_primary: unknown backend \"\(requested)\" — configured backends are: \(names)",
                           to: clientOut)
            return
        }
        let previous = primary.name
        primaryIndex = newIndex
        let confirmation = "primary is now \"\(requested)\" (was \"\(previous)\"); " +
            "reads and returned responses now come from \"\(requested)\", writes still fan out to both"
        writeToolText(clientID: clientID, text: confirmation, to: clientOut)
    }

    /// Handles bridge_status. Reports the primary, the secondary, the backend names, per-series
    /// latency from the stats actor, and one lifetime count of secondary write failures. The
    /// failure count is not kept per backend.
    private func handleStatus(clientID: JSONValue, clientOut: FileHandle) async throws {
        let snap = await stats.snapshot()
        var lines: [String] = []
        lines.append("primary:   \(primary.name)")
        lines.append("secondary: \(secondary.name)")
        lines.append("backends:  \(backends.map(\.name).joined(separator: ", "))")
        if snap.series.isEmpty {
            lines.append("stats:     (no traffic yet)")
        } else {
            lines.append("stats:")
            for s in snap.series {
                lines.append(String(format: "  %@: mean %.2f ms  p95 %.2f ms  n=%d",
                                    s.label, s.mean * 1000, s.p95 * 1000, s.totalCount))
            }
        }
        lines.append("secondary write failures (non-fatal): \(snap.secondaryFailureCount)")
        writeToolText(clientID: clientID, text: lines.joined(separator: "\n"), to: clientOut)
    }

    // MARK: - Response writers

    /// Writes a successful tool result whose single text block is `text`.
    private func writeToolText(clientID: JSONValue, text: String, to clientOut: FileHandle) {
        let envelope = JSONValue.object([
            "jsonrpc": .string("2.0"),
            "id": clientID,
            "result": .object([
                "content": .array([
                    .object(["type": .string("text"), "text": .string(text)]),
                ]),
                "isError": .bool(false),
            ]),
        ])
        if let data = try? JSONEncoder().encode(envelope) { writeLine(data, to: clientOut) }
    }

    /// Writes a tool result flagged `isError: true` with the given message. Used
    /// for bridge-tool misuse (bad/unknown backend name) so the client gets a clean
    /// actionable message rather than a JSON-RPC protocol error.
    private func writeToolError(clientID: JSONValue, message: String, to clientOut: FileHandle) {
        let envelope = JSONValue.object([
            "jsonrpc": .string("2.0"),
            "id": clientID,
            "result": .object([
                "content": .array([
                    .object(["type": .string("text"), "text": .string(message)]),
                ]),
                "isError": .bool(true),
            ]),
        ])
        if let data = try? JSONEncoder().encode(envelope) { writeLine(data, to: clientOut) }
    }

    /// Writes a JSON-RPC PROTOCOL error to the client — an `error` member, not an
    /// `isError` tool result. Used only for frames the bridge refuses at the
    /// boundary; nothing is sent to any backend on this path.
    ///
    /// The id is null because a refused frame has no id the bridge can trust: it
    /// either failed to parse, or failed the envelope test, so any `id` bytes
    /// inside it are not a JSON-RPC id. JSON-RPC 2.0 prescribes a null id for
    /// exactly this case. The bridge and its backends must give a client the same
    /// answer, or the client sees two different protocols depending on how far its
    /// frame happened to travel.
    ///
    /// This is distinct from `writeToolError`, which reports bridge-TOOL misuse
    /// as a successful call carrying `isError: true`. A frame that is not a valid
    /// JSON-RPC message never reached a tool, so it cannot be reported as one.
    private func writeProtocolError(code: Int, message: String, to clientOut: FileHandle) {
        let envelope = JSONValue.object([
            "jsonrpc": .string("2.0"),
            "id": .null,
            "error": .object([
                "code": .number(Double(code)),
                "message": .string(message),
            ]),
        ])
        if let data = try? JSONEncoder().encode(envelope) { writeLine(data, to: clientOut) }
    }

    /// Reports only the recoverable, fully drained reply-cap failure. Unlike a rejected
    /// client frame, this error belongs to a valid request and therefore carries its id.
    private func writeBackendReplyError(_ error: RawMCPBackend.ReplyTooLarge,
                                        clientID: JSONValue, to clientOut: FileHandle) {
        let envelope = JSONValue.object([
            "jsonrpc": .string("2.0"),
            "id": clientID,
            "error": .object([
                // JSON-RPC internal error: the backend could not supply a bounded reply.
                "code": .number(-32603),
                "message": .string(error.description),
            ]),
        ])
        if let data = try? JSONEncoder().encode(envelope) { writeLine(data, to: clientOut) }
    }

    /// Writes one response line (appending the newline framing) to the client.
    private func writeLine(_ data: Data, to clientOut: FileHandle) {
        var out = data
        out.append(0x0A)
        clientOut.write(out)
    }
}
