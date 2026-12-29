// ModesDispatchTests+StickyStateAndSchema.swift: sticky-state rules (E, F, unrecognized modes),
// the double-hint wire gate, and the mode: global-modifier schema contract (I).
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension ModesDispatchTests {

    // MARK: - E. Last-declared mode wins

    @Test("Second mode declaration replaces first in sticky state")
    func lastDeclaredWins() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        _ = try await dispatchEstateStatus(dispatcher, mode: "Filing")
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Rows")
        let sticky = await dispatcher.modeSessionState.stickyDeclaration
        #expect(sticky?.modeName == "Recall")
        #expect(sticky?.recognizedRecallVariant == .rows)
    }

    // MARK: - F. Bare mode name clears variant

    @Test("Bare mode name clears any prior variant for that mode")
    func bareModeNameClearsVariant() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Set a variant first.
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Answer")
        let beforeVariant = await dispatcher.modeSessionState.stickyDeclaration?.recognizedRecallVariant
        #expect(beforeVariant == .answer)

        // Declare bare Recall — should clear the variant.
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall")
        let afterVariant = await dispatcher.modeSessionState.stickyDeclaration?.recognizedRecallVariant
        #expect(afterVariant == nil)
        // But mode name is still "Recall".
        let afterName = await dispatcher.modeSessionState.stickyDeclaration?.modeName
        #expect(afterName == "Recall")
    }

    // MARK: - Unrecognized mode must not clobber valid sticky state

    /// Gate: an unrecognized mode declaration is IGNORED ENTIRELY —
    /// it must NOT replace a prior valid sticky declaration.
    ///
    /// How it fails if reverted: recordCall sets stickyDeclaration = m for any m,
    /// so the unknown "Quantum" would overwrite "Recall=Auto" and the assert fires.
    @Test("Unrecognized mode declaration does not clobber valid sticky state")
    func unknownModeDoesNotClobberStickyState() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Declare a valid mode first.
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Auto")
        let afterValid = await dispatcher.modeSessionState.stickyDeclaration
        #expect(afterValid?.modeName == "Recall", "valid mode must be sticky")
        #expect(afterValid?.recognizedRecallVariant == .auto, "valid variant must be sticky")

        // Now declare an unrecognized mode — must NOT overwrite the valid sticky state.
        _ = try await dispatchEstateStatus(dispatcher, mode: "QuantumUnknown")
        let afterUnknown = await dispatcher.modeSessionState.stickyDeclaration
        #expect(afterUnknown?.modeName == "Recall",
                "Valid sticky must survive an unrecognized mode declaration; got: \(String(describing: afterUnknown?.modeName))")
        #expect(afterUnknown?.recognizedRecallVariant == .auto,
                "Valid variant must survive an unrecognized mode declaration")
    }

    // MARK: - Wire-text double-hint gate

    /// Gate: unknown mode → wire text must NOT contain "hint: hint:" double prefix.
    ///
    /// Swift's unknownHint returns bare text; appendingHint prepends "hint: ".
    /// This test would fail if unknownHint were changed to include "hint: " —
    /// the double prefix "hint: hint: …" would appear and the assertion would fire.
    ///
    /// Note: the static ARIA protocol block contains "Watch for hint: lines…" so
    /// the total count of "hint:" in the response is 2 when correct (protocol + hint).
    @Test("Unknown mode wire text must not contain double 'hint: hint:' prefix")
    func unknownModeNoDoubleHintPrefix() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        let text = try await dispatchEstateStatus(dispatcher, mode: "QuantumNonExistentMode")
        // The mode hint must be present.
        #expect(text.contains("QuantumNonExistentMode"), "Hint must mention the unknown mode name")
        // The double-prefix bug would produce "hint: hint: …" — assert it is absent.
        #expect(!text.contains("hint: hint:"),
                "Wire text must not contain double 'hint: hint:' — unknownHint must return bare text")
    }

    // MARK: - I. mode: global-modifier contract (documented once)

    // `mode` is not injected into every tool schema: it is a
    // global modifier stripped at the ARIA door before decode, absent
    // from all per-tool input schemas except the handful that declare their own
    // `mode` field (owner operations, read at runtime). The full grammar is
    // documented once in the moot_help directory response under global_modifiers,
    // and the session orientation payload names it.
    @Test("v2 mode: global-modifier contract — no per-tool injection, moot_help documents once")
    func modeArgInEveryToolSchema() async throws {
        let registry = AriaV2SelectedCatalog.registry(environment: [:])

        // Owner operations: those whose catalog input schema declares a `mode` field
        // for operational reasons (e.g. classification mode, import mode). The v2
        // global-modifier contract says ALL other operations must not carry mode in
        // their schema — mode is stripped at the ARIA door before decode.
        //
        // The allowedOwners set is a hand list; the operations are read from the
        // catalog at runtime and compared against it, so a new owner fails this gate
        // rather than being silently absorbed. If a new operation legitimately
        // declares mode, add it to allowedOwners and document why.
        let allowedOwners: Set<String> = [
            "moot_reclassify_fdc",  // FDC mode: suspectOnly|all
            "moot_palace_import",   // import mode: foreground|background (json import)
            "moot_vault_import",    // import mode: foreground|background
            "moot_lens_partial_cue", // cue mode: feelsLike|aboutThis|fromThen
            "moot_recall_shaped",   // signal read mode: only (an explicit `signal` is read alone; INTERFACE §recall_shaped)
        ]

        // Assertion 1: no operation outside the allowed owner set has mode in its schema.
        let unexpectedWithMode = registry.operations.filter { op in
            guard !allowedOwners.contains(op.publicName) else { return false }
            return op.inputSchema.objectValue?["properties"]?.objectValue?["mode"] != nil
        }
        #expect(unexpectedWithMode.isEmpty,
                "v2 contract: only owner operations may have mode in their schema. Unexpected: \(unexpectedWithMode.map(\.publicName).joined(separator: ", "))")

        // Assertion 2: moot_help directory response carries global_modifiers naming "mode".
        let helpService = AriaV2HelpService(registry: registry)
        let helpJSON = helpService.render(try AriaV2HelpRequest(arguments: .object([:])))
        let globalModifiers = helpJSON.objectValue?["structuredContent"]?
            .objectValue?["data"]?.objectValue?["global_modifiers"]?.stringValue
        let modText = try #require(globalModifiers,
            "moot_help directory must carry a global_modifiers key")
        #expect(modText.contains("mode"),
            "global_modifiers entry must describe the mode modifier")
        #expect(modText == AriaV2HelpService.globalModifiersHelpText,
            "global_modifiers entry must equal AriaV2HelpService.globalModifiersHelpText")

        // Assertion 3: session orientation protocol names mode.
        #expect(ToolDispatcher.ARIASessionProtocol.contains("mode:"),
            "ARIASessionProtocol must reference mode: so a fresh AI client knows the modifier exists")
    }
}
