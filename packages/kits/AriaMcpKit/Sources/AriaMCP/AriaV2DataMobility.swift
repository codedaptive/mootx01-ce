import AriaMCPWire
import Foundation
import GeniusLocusKit
import PersistenceKit
import ServingLib
import VaultKit

public struct AriaV2DataMobility: Sendable {
    public let authority: any AriaV2DataMobilityAuthority
    public init(authority: any AriaV2DataMobilityAuthority) { self.authority = authority }

    public func execute(tool: String, arguments: JSONValue) async throws -> JSONValue {
        try await execute(try AriaV2DataMobilityRequest.decode(tool: tool, arguments: arguments), arguments: arguments)
    }

    /// Runs a request the selected dispatcher decoded; a write's confirmation
    /// reads the arguments rebuilt from it (`confirmationArguments`).
    public func execute(_ request: AriaV2DataMobilityRequest) async throws -> JSONValue {
        try await execute(request, arguments: request.confirmationArguments)
    }

    /// Runs `request` and replies: a read with its outcome, a write with its
    /// confirmation built from `arguments` (the caller's object) and the outcome.
    func execute(_ request: AriaV2DataMobilityRequest, arguments: JSONValue) async throws -> JSONValue {
        do {
            let outcome = try await authority.execute(request)
            let confirmation = AriaV2DataMobilityConfirmation.reply(tool: request.tool, arguments: arguments, server: outcome.data)
            let data = confirmation?.data ?? outcome.data
            var result = AriaV2Envelope.success(tool: request.tool, effect: request.effect, data: data, meta: ["completeness": .string("incomplete")], compactText: confirmation?.text ?? outcome.compactText)
            // return_id_map: the caller asked for the id_map, which the data then
            // carries; a second text block repeats it for text-only callers that
            // cannot read structuredContent.
            // Block shape: {"id_map":{"<record id>":"<drawer id>",…}}.
            if case .jsonImport(_, _, let returnIDMap, _) = request, returnIDMap {
                result = Self.appendIDMapBlock(result, from: data)
            }
            return result
        } catch let failure as AriaV2DataMobilityLower.Failure {
            switch failure {
            case .refusal(let refusal):
                return AriaV2Envelope.refusal(tool: request.tool, error: refusal)
            }
        } catch let VaultKitError.seedFileInvalid(message) {
            // A seed file that failed to decode is the CALLER's argument
            // problem: the bridge's message names the
            // offending record, and the same call again will not help. Only
            // this class is surfaced as text; every other lower failure — a
            // path that does not resolve, a collision, a write fault — stays
            // the availability refusal below so paths and estate contents
            // cannot be oracled.
            return AriaV2Envelope.refusal(tool: request.tool, error: .init(code: "invalid_argument", message: message, retryable: false))
        } catch {
            Logging.stderr.log("[aria-mcp] \(request.tool) refused: \(String(describing: error))")
            if let refusal = Self.storageClass(of: error).flatMap(AriaV2DataMobilityLower.storageRefusal) {
                // For contention and availability failures of the estate's
                // storage the caller gets the class's code, retryability and
                // fixed text, and nothing from the failure itself; a busy
                // estate is a retry, an unavailable one is not.
                return AriaV2Envelope.refusal(tool: request.tool, error: refusal)
            }
            // The envelope stays the opaque availability refusal (no path or
            // content oracle); the cause goes to stderr only, so a refused call
            // can be diagnosed from the server's log.
            return AriaV2Envelope.refusal(tool: request.tool, error: .init(code: "mobility_unavailable", message: "The requested data-mobility operation is unavailable in the selected estate.", retryable: false))
        }
    }

    private static func storageClass(of error: any Error) -> StorageErrorClass? {
        switch error {
        case let VerbError.underlyingStorageFailure(_, storageClass, _): return storageClass
        case let storageError as StorageError: return storageError.errorClass
        default: return nil
        }
    }

    /// Append a second content text block carrying `{"id_map":{…}}` to a v2 envelope
    /// result.  Used by `moot_json_import` when `return_id_map=true`.
    ///
    /// The envelope carries `data.id_map` in `structuredContent` when the caller opted
    /// in; this second block serves text-only callers that cannot read structuredContent.
    ///
    /// Returns the original result unchanged when the id_map cannot be extracted or
    /// serialized; both conditions signal a programmer error (data contract violation)
    /// so the receipt is still delivered without the second block rather than failing.
    /// Internal (not private) so `MCPNumberTokenConformanceTests` can check its
    /// number text.
    static func appendIDMapBlock(_ result: JSONValue, from data: JSONValue) -> JSONValue {
        guard case .object(var responseObj) = result,
              case .array(var content) = responseObj["content"],
              case .object(let dataObj) = data,
              let idMapValue = dataObj["id_map"] else { return result }

        let mapObject = JSONValue.object(["id_map": idMapValue])
        guard let mapJSON = drainingAutoreleasePool({
                  (try? JSONSerialization.data(
                      withJSONObject: mapObject.foundationObject,
                      options: [.sortedKeys, .withoutEscapingSlashes]))
                      .flatMap { String(data: $0, encoding: .utf8) }
              }) else { return result }

        content.append(.object(["type": .string("text"), "text": .string(mapJSON)]))
        responseObj["content"] = .array(content)
        return .object(responseObj)
    }
}
