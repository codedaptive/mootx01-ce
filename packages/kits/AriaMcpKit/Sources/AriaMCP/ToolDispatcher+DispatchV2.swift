import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

// MARK: - V2 dispatch

extension ToolDispatcher {
    /// Entry point for every v2 tool call. Handles frozen posture, advances the
    /// §12.5 coaching session counter, dispatches to `executeV2Core`, and applies
    /// any coaching hint and periodic coaching block before returning.
    ///
    /// The record (ingress) phase runs after the frozen guard and after decode.
    /// Counting sits there because a frozen refusal is not a call and a decode
    /// failure is not a call. The transform phase runs in dispatch() before
    /// decode so a hook can remove a key the strict decoder rejects.
    /// Do not inject per-arm inside `executeV2Core`.
    ///
    /// `rawArguments` is the `[String: JSONValue]` map after the transform phase,
    /// forwarded so the record (ingress) chain receives the same arguments that
    /// the decoder accepted.
    func dispatchV2(
        _ request: AriaSurfaceRequest,
        rawArguments: [String: JSONValue],
        modeDeclaration: ModeDeclaration?
    ) async -> JSONValue {
        // Load estate-provisioned modes preferences on the first v2 call of
        // this session. The outer guard prevents the async estate read from
        // firing on every call — only the first call of the session reaches
        // the coordinator. Falls back silently when the estate has no stored
        // modes config; spec defaults (stickyEnabled=true, coachingCalls=25)
        // remain in effect.
        if await !modeSessionState.configuredFromEstate {
            if let manifest = try? await kit.provisionedModesConfig(for: handle) {
                await modeSessionState.applyPreferences(
                    stickyEnabled: manifest.stickyEnabled,
                    coachingCalls: manifest.coachingCalls
                )
            }
        }

        if let refusal = posture.frozenRefusal(tool: request.toolName) {
            return withRefusalMeta(
                AriaV2Envelope.refusal(tool: request.toolName, error: refusal), tool: request.toolName)
        }

        // Build the per-call chain from the production factory. Construction
        // fails only on a duplicate name or position, both programmer errors in
        // a hard-coded list — `try!` follows the precedent at executeV2Core's
        // `try! AriaV2CapabilityDigest.digest`.
        //
        // The record (ingress) chain runs after the frozen guard so the session
        // counter does not advance on frozen refusals (which return above) or
        // on decode failures (which throw before dispatchV2 is reached). The
        // transform phase ran in dispatch() before decode; counting runs here
        // because a refused call is not a call.
        let chain = try! AriaV2CallChain(
            registrations: ariaV2ProductionRegistrations(
                request: request,
                modeSessionState: modeSessionState,
                modeDeclaration: modeDeclaration
            )
        )
        // Record phase: the coaching hook calls recordCall on admitted, decoded
        // calls. Refused and decode-failed calls both return before this point.
        let ingressOutcome = await chain.runIngress(
            toolName: request.toolName,
            arguments: .object(rawArguments)
        )

        // Execute the v2 operation — all business logic lives in executeV2Core.
        // A refusal gains its meta here, before egress, so the serialized
        // trailing block (egress position 40) carries it.
        let coreResult = withRefusalMeta(await executeV2Core(request), tool: request.toolName)

        // Egress: the coaching hook applies hint and periodic block. A halt
        // payload from any future gate registered at egress position 1 is
        // already the result, so it is honoured without additional code here.
        // The `failures` field is not consumed: no concern registered today
        // can throw.
        let egressOutcome = await chain.runEgress(
            toolName: request.toolName,
            result: coreResult,
            ingressOutcome: ingressOutcome
        )
        return egressOutcome.result
    }

    /// A refusal's `meta`: this serve's build serial and
    /// capability digest, and the tool's catalog effect. Every name reaching
    /// here decoded against the effective registry, so the lookup cannot
    /// miss; were it to, the refusal is returned without meta rather than
    /// with a guessed effect.
    private func withRefusalMeta(_ result: JSONValue, tool: String) -> JSONValue {
        guard let effect = effectiveRegistry.operation(named: tool)?.effect else { return result }
        return AriaV2Envelope.withRefusalMeta(
            result, buildID: buildSerial, capabilityDigest: capabilityDigest, effect: effect)
    }
}
