import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

// MARK: - Tier 1: Core Memory runners

extension ToolDispatcher {
    /// `moot_file_memory` — file a new memory drawer into the estate.
    ///
    /// The server owns infrastructure fields: lattice anchor (classified by
    /// the capture seam via EideticLib.lookup; falls back to UDC "000" for UNRESOLVED content),
    /// embedding model ("default"), capture channel (.actuator, cookbook §2.4 —
    /// actuator-driven capture by an MCP AI agent), source type (.imported),
    /// and addedBy (the dispatcher's `serverIdentity`). The caller supplies content, location,
    /// and optional adjectives (kind, sensitivity, exportability).
    func runFileMemory(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let handle = try resolveHandle(args)
        let content = try requireString(args, "content")
        let location = try requireString(args, "location")
        // Subject is REQUIRED at this boundary: the calling AI is the
        // only party that knows what the content asserts, and a subject
        // written at capture is the cheapest one the estate will ever get.
        // The error is instructive rather than the generic missing-argument
        // text because the fix is a register, not just a field.
        guard let subject = args["subject"]?.stringValue else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Missing required argument: subject. Provide one sentence "
                    + "(≤\(DrawerStore.subjectLengthContract) chars) stating what this memory "
                    + "asserts, written for the NEXT AI that will scan it — telegraphic, "
                    + "entities and claims front-loaded, no narrative framing. "
                    + "Example: \"Quarterly planning moved to Thursday; Sarah sends invites Monday.\""
            )
        }
        let trimmedSubject = subject.trimmingCharacters(in: .whitespacesAndNewlines)
        // This runner counts Unicode scalars, not grapheme clusters. The v2
        // surface (ToolDispatcher.dispatch) counts grapheme clusters for the
        // same contract and does not reach this count.
        let subjectLength = trimmedSubject.unicodeScalars.count
        guard subjectLength > 0, subjectLength <= DrawerStore.subjectLengthContract else {
            // Return as an isError result rather than throwing a JSON-RPC protocol error.
            // MCP clients render thrown JSON-RPC errors as bare "Tool execution failed"
            // and discard the message. An isError result puts the contract text in front
            // of the model so it can compress and retry.
            return Self.errorResult(
                "subject must be 1–\(DrawerStore.subjectLengthContract) characters "
                    + "(got \(subjectLength)). One telegraphic sentence in the AI-facing "
                    + "register — compress, don't truncate."
            )
        }
        let sensitivity = try decodeSensitivity(args["sensitivity"])
        let exportability = try decodeExportability(args["exportability"])
        let kind = try decodeContentKind(args["kind"])
        let eventTime: Date?
        if let rawEventTime = try optionalString(args["event_time"], argument: "event_time") {
            guard let parsed = ISO8601DateFormatter().date(from: rawEventTime) else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "event_time is not a valid ISO8601 instant: \(rawEventTime)"
                )
            }
            eventTime = parsed
        } else {
            eventTime = nil
        }
        // `impatient` is an execution option on the write verb, mirroring
        // how `scoring` is an option on the recall verb — it is threaded to the
        // GLK verb param, NOT stamped onto the CaptureFrame schema. Default
        // false = regular mode (write returns immediately; encoding is
        // background). True = inline-encode before returning.
        let impatient = try optionalBool(args["impatient"], argument: "impatient") ?? false
        let mode: WriteMode = impatient ? .impatient : .regular
        // optional `wing` argument routes this memory into a specific wing.
        // When supplied, the drawer files into that wing.
        // When absent, defaults to LocusKit.defaultWingName ("Agentic Memory") — the AI's
        // working memory wing. `location` maps to room only and never encodes a wing.
        let wing: String? = try optionalString(args["wing"], argument: "wing") ?? LocusKit.defaultWingName
        // location is a caller-facing subject-matter hint; map it to the
        // room field (structural coordinate) only.
        let room = location
        // Pass the unclassified sentinel anchor to the capture seam. The seam
        // (GeniusLocusKit.capture(_:_:mode:now:)) classifies the content via
        // EideticLib.lookup when it sees the "000" sentinel — one classification
        // door for all capture paths (file_memory, vault import, branch promotion),
        // so there is no per-caller FDC call.
        let frame = CaptureFrame(
            content: content,
            channel: Self.defaultChannel,
            room: room,
            latticeAnchor: Self.defaultLatticeAnchor,
            addedBy: serverIdentity,
            embeddingModelID: Self.defaultEmbeddingModelID,
            sensitivity: sensitivity,
            kind: kind,
            provenanceChannel: .mcpAgent,
            sourceType: .imported,
            eventTime: eventTime,
            exportability: exportability,
            wing: wing,
            subject: trimmedSubject
        )
        // Mode-aware capture: regular enqueues the encode job (background
        // semantic indexing); impatient encodes inline before returning.
        let drawer = try await kit.capture(handle, frame, mode: mode, now: now)
        // Resolve the drawer's parentNodeId to a display room name via the
        // node tree (a Drawer carries no stored wing/room).
        let nodeNames = try await kit.resolveNodeNames(handle, 
            parentNodeIds: [drawer.parentNodeId])
        let roomName = nodeNames[drawer.parentNodeId]?.room ?? ""
        return Self.textResult([
            "filed memory \(drawer.id)",
            "room: \(roomName)",
            "lineage: \(drawer.lineageID.uuidString)",
        ].joined(separator: "\n"))
    }
}
