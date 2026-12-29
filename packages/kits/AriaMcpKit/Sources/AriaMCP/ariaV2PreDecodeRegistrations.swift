import AriaMCPWire
import ServingLib

/// Build the pre-decode (transform-phase) chain registration for one v2 call.
///
/// Called per call from `ToolDispatcher.dispatch` before `AriaSurfaceDecoder.decode`.
/// These registrations carry ONLY transform hooks; no ingress or egress hooks are
/// present.
///
/// The mode concern's transform hook performs two jobs, in order:
///   1. **Recall answer injection:** when `answer` is absent and the tool is
///      `moot_memory_search` and the session has a sticky Recall variant, injects
///      the variant's answer-mode raw value as the `answer` arg before decode.
///      Per-call explicit `answer` always wins — injection only fires when the key
///      is absent.
///   2. **Mode arg stripping:** strips the `mode` global modifier from arguments so
///      the strict decoder never sees it, unless the operation owns `mode` in its
///      `inputSchema` (collision). The dispatcher parses the declaration from the
///      original arguments and carries it directly into this call's post-decode
///      registrations.
///
/// - Parameters:
///   - environment: The process-environment dictionary used to select the v2 catalog.
///   - modeSessionState: The per-session state actor.
/// The report_withheld transform follows mode and strips its call-local opt-in.
/// - Returns: Transform-only registrations for mode, report_withheld, chest_diversity and event_window.
func ariaV2PreDecodeRegistrations(
    environment: [String: String],
    modeSessionState: ModeSessionState
) -> [AriaV2ChainRegistration] {

    let transformHook: @Sendable (String, JSONValue) async throws -> JSONValue = { toolName, arguments in
        var args = arguments.objectValue ?? [:]

        // --- Recall answer injection (before mode stripping) ---
        // Per-call explicit `answer` always wins. Only inject when the key is absent,
        // the tool is moot_memory_search, and the session has a sticky Recall variant.
        // The injected value causes AriaSurfaceDecoder to decode answer=<variant> rather
        // than defaulting to PackagerAnswerMode.never, enabling the auto/always gate path.
        if toolName == "moot_memory_search",
           args["answer"] == nil,
           let answerMode = await modeSessionState.stickyRecallAnswerMode {
            args["answer"] = .string(answerMode)
        }

        // --- Mode arg stripping ---
        // Ownership is read at runtime from AriaV2SelectedCatalog.registry(environment:) —
        // the v2 registry, not the v1 projected-tool list. Five operations declare `mode`
        // in their v2 inputSchema: moot_reclassify_fdc, moot_palace_import, moot_vault_import,
        // moot_recall_shaped, moot_lens_partial_cue. An operation added later that declares `mode` is excluded here
        // automatically, without a code change. When an operation owns `mode`, the key is
        // left untouched — the decoder will see and handle it normally.
        if args["mode"] != nil {
            if !ariaV2OperationOwnsMode(toolName: toolName, environment: environment) {
                // Strip the global modifier so the strict decoder never sees it.
                args["mode"] = nil
            }
        }
        return .object(args)
    }

    return [
        AriaV2ChainRegistration(
            concernName: "mode",
            transform: (position: AriaV2ChainPositions.transformReserved, hook: transformHook)
        ),
        AriaV2ChainRegistration(concernName: "report_withheld", transform: (position: 2, hook: { _, arguments in
            guard var args = arguments.objectValue else { return arguments }
            await AriaV2Withheld.call?.configure(args.removeValue(forKey: "report_withheld"))
            return .object(args)
        })),
        // `chest_diversity`: stripped here so the strict decoder
        // never sees it; the recall operations read it through
        // `AriaV2ChestDiversity.value` and pass it to GLK as the request's
        // `chestDiversity` override.
        AriaV2ChainRegistration(concernName: "chest_diversity", transform: (position: 3, hook: { _, arguments in
            guard var args = arguments.objectValue else { return arguments }
            await AriaV2ChestDiversity.call?.configure(args.removeValue(forKey: "chest_diversity"))
            return .object(args)
        })),
        // `start_date` / `end_date`: the universal event-time
        // window, stripped here so the strict decoder never sees either key; the
        // row-returning operations read it through `AriaV2EventWindow` and AND it
        // into their frame as eventAfter / eventBefore before the fetch.
        AriaV2ChainRegistration(concernName: "event_window", transform: (position: 4, hook: { _, arguments in
            guard var args = arguments.objectValue else { return arguments }
            await AriaV2EventWindow.call?.configure(
                start: args.removeValue(forKey: AriaV2EventWindow.startKey),
                end: args.removeValue(forKey: AriaV2EventWindow.endKey))
            return .object(args)
        }))
    ]
}
