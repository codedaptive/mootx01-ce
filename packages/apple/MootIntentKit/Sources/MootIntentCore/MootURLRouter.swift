import Foundation
import ServingLib

// MARK: - MootURLRouter  (x-callback-url)
// Kept whole past 150 lines (small-files rule 3): route(_:using:) reads the private allowlists and helpers, so a split would widen their access.
//
// Parses `mootx01://x-callback-url/<verb>?…&x-success=…&x-error=…` and routes
// the verb through the in-process ARIA tool surface, then constructs the
// x-callback return URL the calling app expects. URL-scheme registration
// (Info.plist CFBundleURLTypes) is a packaging step outside this file.
//
// Mapping (ARIA Lexicon → Apple Surfaces: Mapping, x-callback column): the verb
// path segment selects the moot_* tool; the recall query items named in
// `allowedRecallParameters` become tool arguments, and any other query item
// refuses the URL; x-success / x-error carry the caller's return URLs per the
// x-callback-url 1.0 spec (https://x-callback-url.com/specifications/).
//
// Security: three hardening layers are active.
//
// 1. Verb allowlist: the URL surface is READ-ONLY. Only `recall` is
//    permitted over x-callback-url. Every verb that mutates persistent estate
//    state (capture, reanchor, expunge, withdraw, mutate) is rejected with
//    .notHandled before the substrate is touched, as is any other verb not on
//    the allowlist.
//
//    The invariant, binding on anyone extending this allowlist: an inbound
//    URL carries NO trustworthy caller identity on any platform — any local
//    process, any <iframe src="mootx01://…">, any link a user clicks can
//    compose one — so no verb that causes a persistent estate mutation may
//    be admitted here without an explicit, per-invocation user confirmation
//    that names the operation and shows the content or target. No such
//    confirmation surface exists on this path, so this router performs no
//    mutation. Mutations are issued by the host through its own confirmed,
//    authenticated path, which requires local device authentication before
//    it runs. Do not add an origin/caller check instead: it cannot be made
//    trustworthy and would only look like validation.
//
// 2. Callback-scheme allowlist: the host MUST pass the set of URL schemes
//    it considers safe when constructing this router. The router only builds
//    a return URL if the x-success/x-error callback's scheme is in that set.
//    An empty set (the default) means returnURL is always nil and the host
//    decides what to open — this prevents an open-redirect where a malicious
//    caller supplies x-success=https://attacker.example/… and the app opens
//    an arbitrary URL on their behalf.
//
// 3. Argument allowlist and export gate: the URL names its own tool arguments,
//    so only the keys in `allowedRecallParameters` are admitted. Any other key,
//    `filter` and `estate_id` included, refuses the URL before the substrate is
//    reached. The recall then passes through `ExportGate`, so every recall over
//    this surface is limited to exportable drawers. A `limit` above
//    `maximumLimit` is clamped to it, which bounds what one URL can pull.

public struct MootURLRouter: Sendable {

    public static let scheme = "mootx01"
    public static let host = "x-callback-url"

    /// The largest `limit` a URL may request. A larger value is clamped to this
    /// ceiling rather than refused, so one unauthenticated URL cannot pull an
    /// unbounded number of rows.
    public static let maximumLimit = 50

    // Read-only verbs that x-callback-url is permitted to invoke. Nothing
    // that writes, moves, or erases estate state belongs here — see the
    // security header for the invariant an extension must meet.
    private static let allowedVerbs: Set<String> = ["recall"]

    // Query items the recall verb accepts as tool arguments, each forwarded
    // under its own name. Every other non-x- query item refuses the URL.
    private static let allowedRecallParameters: Set<String> = ["query", "wing", "limit"]

    // Mutating verbs the router names so the rejection can say why. Kept apart
    // from the generic unknown-verb branch only for that message; membership
    // here grants nothing.
    private static let mutatingVerbs: Set<String> = ["capture", "reanchor"]

    // URL schemes the router may use when constructing a return URL.
    // The host configures this at init time; an empty set means the router
    // never auto-opens a callback URL (the host decides). Any x-success /
    // x-error whose scheme is not in this set is silently dropped from
    // returnURL to prevent open-redirect abuse.
    private let permittedCallbackSchemes: Set<String>

    // Mapping from verb path segment to the moot_* tool name.
    // Kept in this router (rather than importing the host's verb map) so
    // MootIntentKit has no dependency on the host.
    private static let verbToTool: [String: String] = [
        "recall": "moot_memory_search",
    ]

    /// - Parameter permittedCallbackSchemes: URL schemes the router may use
    ///   when building x-success / x-error return URLs. Pass an empty set
    ///   (the default) to disable automatic return-URL construction; the host
    ///   is then responsible for opening any callback. Pass e.g. `["myapp"]`
    ///   to allow `myapp://…` callbacks. Schemes not in this set are stripped
    ///   from `returnURL` in the Outcome.
    public init(permittedCallbackSchemes: Set<String> = []) {
        self.permittedCallbackSchemes = permittedCallbackSchemes
    }

    /// The outcome of routing one inbound URL.
    public enum Outcome: Sendable, Equatable {
        /// A return URL to open (the x-success or x-error callback with the
        /// result appended), or nil if the caller supplied no callback or the
        /// callback scheme was not in the permitted-schemes allowlist.
        case routed(returnURL: URL?, resultText: String, isError: Bool)
        /// The URL did not match the router's scheme/host/verb grammar, the verb
        /// was not in the read-only allowlist, or a query item or limit was refused.
        case notHandled(reason: String)
    }

    /// Route one inbound URL. Pure of side effects except the substrate call;
    /// the host (an app's onOpenURL) decides whether to open `returnURL`.
    public func route(_ url: URL, using caller: any MootToolCalling) async -> Outcome {
        guard url.scheme == Self.scheme else {
            return .notHandled(reason: "scheme is not \(Self.scheme)://")
        }
        guard url.host == Self.host else {
            return .notHandled(reason: "host is not \(Self.host)")
        }
        // The verb is the first path segment: /capture, /recall, …
        let verb = url.path.split(separator: "/").first.map(String.init) ?? ""

        // Mutating verbs are named first so the rejection explains itself:
        // this surface is unauthenticated, so estate mutations require the
        // consented, authenticated host path instead.
        guard !Self.mutatingVerbs.contains(verb) else {
            return .notHandled(reason: "verb mutates the estate and is not permitted "
                + "over x-callback-url: \(verb)")
        }
        // Verb allowlist: everything not read-only is rejected before
        // touching the substrate.
        guard Self.allowedVerbs.contains(verb) else {
            return .notHandled(reason: "verb not permitted over x-callback-url: \(verb)")
        }

        guard let tool = Self.verbToTool[verb] else {
            return .notHandled(reason: "unknown or non-invokable verb: \(verb)")
        }

        let components = URLComponents(url: url, resolvingAgainstBaseURL: false)
        let items = components?.queryItems ?? []
        let xSuccess = items.first(where: { $0.name == "x-success" })?.value
        let xError = items.first(where: { $0.name == "x-error" })?.value

        // Callback parameters (x-*) are routing metadata and never arguments.
        // Every other query item must be on the recall allowlist and is typed as
        // the search tool declares it: `limit` is an integer, the rest are
        // strings. Any other item refuses the URL before the substrate runs.
        var arguments: [String: JSONValue] = [:]
        for item in items where !item.name.hasPrefix("x-") {
            guard Self.allowedRecallParameters.contains(item.name) else {
                return .notHandled(reason: "query parameter not permitted over x-callback-url: \(item.name)")
            }
            guard let value = item.value else { continue }
            if item.name == "limit" {
                // A value Int cannot represent is refused like any other non-integer.
                guard let limit = Int(value), limit >= 1 else {
                    return .notHandled(reason: "limit must be a positive integer over x-callback-url: \(value)")
                }
                arguments["limit"] = .integer(Int64(min(limit, Self.maximumLimit)))
            } else {
                arguments[item.name] = .string(value)
            }
        }

        // The export gate is applied last, so the filter is fixed by the router.
        // A `filter` key never reaches this point: the allowlist refused it above.
        arguments = ExportGate.scoped(arguments)

        let result = await caller.callTool(tool, arguments: arguments)
        // A transport or not-sent failure is also `isError`, so it routes to x-error and never to
        // x-success, the same as a refusal. The router does not branch on
        // `failureOrigin`; the callback carries the text either way.
        let callbackBase = result.isError ? xError : xSuccess

        // Callback-scheme gate: only build a return URL if the callback's
        // scheme is in the host-configured allowlist.
        let rendered = Self.rendered(result)
        let returnURL = callbackBase.flatMap { base -> URL? in
            guard let scheme = URLComponents(string: base)?.scheme,
                  permittedCallbackSchemes.contains(scheme) else { return nil }
            return Self.appendResult(to: base, result: rendered)
        }
        return .routed(returnURL: returnURL, resultText: rendered, isError: result.isError)
    }

    /// The text a callback carries. ARIA v2 answers with compact one-line text
    /// and the rows in `structuredContent`; the admissible rows follow it, one
    /// line each as `memory_id · subject` (or `memory_id` alone when the row has
    /// no subject), in server order. `StructuredRecallResults.drawers(from:)`
    /// drops gated rows, so none appears here. A reply with no admissible rows
    /// is its compact text alone. Rendering reads the structured rows only,
    /// never the text block, for the reason `StructuredRecallResults` gives.
    static func rendered(_ result: IntentCallResult) -> String {
        let lines = StructuredRecallResults.drawers(from: result.structured).map { drawer -> String in
            guard let subject = drawer.subject else { return drawer.id }
            return "\(drawer.id) · \(subject)"
        }
        return lines.isEmpty ? result.text : ([result.text] + lines).joined(separator: "\n")
    }

    /// Append the result to a caller-supplied x-callback return URL as a
    /// percent-encoded `result` query item, per the x-callback-url spec.
    private static func appendResult(to base: String, result: String) -> URL? {
        guard var components = URLComponents(string: base) else { return nil }
        var items = components.queryItems ?? []
        items.append(URLQueryItem(name: "result", value: result))
        components.queryItems = items
        return components.url
    }
}
