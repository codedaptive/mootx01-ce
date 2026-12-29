import AriaMCPWire
import ServingLib

/// Build the post-decode production chain registrations for one v2 call.
///
/// Called per call because coaching's egress hook captures the decoded request
/// and the session state, both of which vary per call.
///
/// Four registrations are returned:
///   - `"mode"`: ingress at position 5, egress at position 20.
///   - `"coaching"`: ingress at position 10, egress at position 10.
///   - `"report_withheld"`: conditional metadata egress at position 30.
///   - `"structured_text"`: trailing egress at position 40.
///
/// **Ingress order** (5 before 10): the mode ingress reads the call-local declaration
/// and returns its `unknownHint` as per-concern state, before coaching at position 10
/// reads the same immutable declaration and calls `recordCall`.
///
/// **Egress order** (10 before 20): coaching hint fires first; mode hint appends
/// after it, so coaching and mode hints appear in that order in the wire text.
///
/// Construction can only fail on a duplicate concern name or a duplicate
/// position, both programmer errors in this hard-coded list. `ToolDispatch`
/// builds the chain with `try!` for that reason.
///
/// - Parameters:
///   - request: The decoded `AriaSurfaceRequest` for this call.
///   - modeSessionState: The per-session state actor.
/// - Returns: Mode, coaching, and conditional withheld-report registrations.
func ariaV2ProductionRegistrations(
    request: AriaSurfaceRequest,
    modeSessionState: ModeSessionState,
    modeDeclaration: ModeDeclaration? = nil
) -> [AriaV2ChainRegistration] {

    // MARK: Mode ingress hook (position 5)
    //
    // Reads the call-local declaration supplied by the dispatcher and returns
    // its `unknownHint` text as per-concern ingress state. The mode
    // egress hook at position 20 receives this state and calls `applyHint`.
    //
    let modeIngress: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?) = {
        _, arguments in
        // Per-concern state: bare unknownHint text as a string JSONValue, or nil.
        // AriaV2Envelope.applyHint adds the "hint: " prefix — pass the bare text here.
        let state: JSONValue? = modeDeclaration?.unknownHint.map { .string($0) } ?? nil
        return (arguments, state)
    }

    // MARK: Mode egress hook (position 20)
    //
    // Applies the unknown-mode hint to the result when per-concern state is
    // present. Recognised modes (e.g. Recall=Auto) have no unknownHint so this
    // hook is a no-op for them. Never fires on error results (applyHint guards).
    let modeEgress = AriaV2EgressHook.transform({ _, result, state in
        guard let state, case .string(let hint) = state else { return result }
        return AriaV2Envelope.applyHint(hint, to: result)
    })

    // MARK: Coaching ingress (record) hook (position 10)
    //
    // Records the call-local declaration so sticky state and call counters are
    // updated for this call only.
    //
    // The ingress (record) phase runs after decode and after the frozen-mutation
    // guard. Counting runs here because a refused or decode-failed call is not a
    // call. The transform phase runs before decode and must not advance the counter.
    let coachingIngress: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?) = {
        toolName, arguments in
        await modeSessionState.recordCall(toolName: toolName, mode: modeDeclaration)
        return (arguments, nil)
    }

    // MARK: Coaching egress hook (position 10, transform — not a gate)
    //
    // Applies, in order:
    //   1. Hint injection: AriaV2Coach.coachingHint → AriaV2Envelope.applyHint.
    //      Suppressed on error results by AriaV2Coach (§12.5).
    //   2. Periodic block: shouldCoach → snapshot → PeriodicCoach.renderBlock
    //      → AriaV2Envelope.applyCoachingBlock.
    //      Applied to all results including error results.
    let coachingEgress = AriaV2EgressHook.transform({ [request] _, result, _ in
        var r = result
        if let hint = AriaV2Coach.coachingHint(request: request, result: r) {
            r = AriaV2Envelope.applyHint(hint, to: r)
        }
        if await modeSessionState.shouldCoach() {
            let snap = await modeSessionState.snapshot
            r = AriaV2Envelope.applyCoachingBlock(PeriodicCoach.renderBlock(for: snap), to: r)
        }
        return r
    })

    return [
        AriaV2ChainRegistration(
            concernName: "mode",
            ingress: (position: AriaV2ChainPositions.ingressMode, hook: modeIngress),
            egress: (position: AriaV2ChainPositions.egressMode, hook: modeEgress)
        ),
        AriaV2ChainRegistration(
            concernName: "coaching",
            ingress: (position: AriaV2ChainPositions.ingressCoaching, hook: coachingIngress),
            egress: (position: AriaV2ChainPositions.egressCoaching, hook: coachingEgress)
        ),
        AriaV2ChainRegistration(concernName: "report_withheld", egress: (position: 30, hook: .transform({ _, result, _ in
            await AriaV2Withheld.egress(result)
        }))),
        // Last: the serialized structured payload as a trailing text block, so
        // a text-only client (Claude Desktop) receives the whole answer. Runs
        // after redaction so the block never carries what egress withheld.
        AriaV2ChainRegistration(concernName: "structured_text", egress: (position: 40, hook: .transform({ _, result, _ in
            AriaV2Envelope.appendStructuredText(result)
        }))),
    ]
}
