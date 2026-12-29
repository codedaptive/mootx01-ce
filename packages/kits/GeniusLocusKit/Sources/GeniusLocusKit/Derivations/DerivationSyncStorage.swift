import ConvergenceKit
import Foundation
import LocusKit
import PersistenceKit

/// Domain boundary for source-derived sync, wrapping the existing transport
/// storage. Source permission is re-read for every observation and every send.
/// Result payloads never grant access to themselves. Install this same object as
/// the engine storage and manifest.outboundAuthorizer.
public final class DerivationSyncStorage: Storage, OutboundSyncAuthorizing, Sendable {
    /// Evaluates current access to the source drawer of an outbound row: it gets the id the row names and the first stored copy of that drawer.
    public typealias SourceAccess = @Sendable (String, StorageRow) async throws -> Bool
    /// Reports observer failures synchronously; error details use `String(describing:)`.
    public typealias FailureReporter = @Sendable (DerivationSyncFailure) -> Void
    /// The default failure reporter, emitting at error level through GeniusLocusKit's OSLog category.
    public static let logFailure: FailureReporter = { failure in
        GLKLog.kit.error("derivation sync: \(String(describing: failure), privacy: .public)")
    }

    package let base: any Storage
    private let sourceAccess: SourceAccess
    let reportFailure: FailureReporter
    /// Test-only notification after a stream's reporting and observer tasks have finished.
    let observerDidEnd: (@Sendable () -> Void)?
    public static let derivedTables: Set<String> = ["kg_facts", "derivation_results",
        "derivation_result_parts", "fact_derivation_bindings", "kg_fact_canonical_values",
        "derivation_work_claims"]
    /// Wraps transport storage with the caller's source-access check and an observer-failure reporter.
    /// The source-access check is required and has no default; the reporter defaults to `logFailure`.
    /// Delegates to the internal initializer with no end signal.
    public convenience init(wrapping base: any Storage,
                sourceAccess: @escaping SourceAccess,
                reportFailure: @escaping FailureReporter = DerivationSyncStorage.logFailure) {
        self.init(wrapping: base, sourceAccess: sourceAccess, reportFailure: reportFailure,
                  observerDidEnd: nil)
    }

    /// Adds a test-only end signal for each derived-table or drawer observer stream.
    /// Fires after abandonment reporting and the stream's worker, feeds and retry timers finish, not at cancellation.
    /// Production construction installs no signal and keeps its unawaited cleanup path.
    internal init(wrapping base: any Storage,
                  sourceAccess: @escaping SourceAccess,
                  reportFailure: @escaping FailureReporter = DerivationSyncStorage.logFailure,
                  observerDidEnd: (@Sendable () -> Void)?) {
        self.base = base; self.sourceAccess = sourceAccess
        self.reportFailure = reportFailure
        self.observerDidEnd = observerDidEnd
    }

    public func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        try await permitsOutbound(table: table, values: values, rows: base.rowStore)
    }
    private func permitsOutbound(table: String, values: [String: TypedValue], rows: any RowStore) async throws -> Bool {
        guard table == "drawers" || Self.derivedTables.contains(table) else { return true }
        guard let sourceID = try await sourceID(table: table, values: values, rows: rows) else { return false }
        let drawers = try await Self.sourceDrawers(sourceID, rows: rows)
        guard !drawers.isEmpty else { return false }
        // The drawer may be stored under both UUID spellings, and either copy can
        // carry the stricter bitmap: every copy must permit the send (fail closed).
        for source in drawers {
            let bitmap: Int64
            switch source["adjectiveBitmap"] {
            case .bitmap(let v)?, .int(let v)?: bitmap = v
            default: return false
            }
            let tier = (bitmap >> 6) & 63
            // Only declared nonterminal states may authorize a send.
            guard let state = State(rawValue: Int(bitmap & 63)),
                  state != .rejected, state != .tombstoned, (tier == 0 || tier == 16),
                  source["tombstonedAt"] == nil || source["tombstonedAt"] == .null else { return false }
            if let filtered = base as? SensitivityFilteredStorage,
               tier > Int64(filtered.syncCeiling.rawValue) { return false }
        }
        return try await sourceAccess(sourceID, drawers[0])
    }

    private func row(_ table: String, _ column: String, _ value: String, rows: any RowStore) async throws -> StorageRow? {
        try await rows.query(table: table,
            where: .eq(Column(table: table, name: column), .text(value)),
            orderBy: [], limit: 1, offset: nil).first
    }
    static func text(_ values: [String: TypedValue], _ key: String) -> String? {
        switch values[key] {
        case .text(let s)?: return s
        case .uuid(let id)?: return id.uuidString.lowercased()
        default: return nil
        }
    }
    private func resultSource(_ id: String, rows: any RowStore) async throws -> String? {
        guard let result = try await row("derivation_results", "id", id, rows: rows) else { return nil }
        return try Self.validatedResultSource(result.values)
    }
    private static func validatedResultSource(_ values: [String: TypedValue]) throws -> String? {
        guard case .blob(let bytes)? = values["envelope"],
              let result = try? ReceivedJSON.decode(DerivationResult.self, from: bytes),
              try result.validatesIdentity(), text(values, "id") == result.resultID,
              text(values, "source_id") == result.workKey.sourceRevision.sourceID else { return nil }
        return result.workKey.sourceRevision.sourceID
    }
    private func sourceID(table: String, values: [String: TypedValue], rows: any RowStore) async throws -> String? {
        switch table {
        case "drawers": return Self.text(values, "id")
        case "kg_facts": return Self.text(values, "sourceDrawerID")
        case "derivation_results": return try Self.validatedResultSource(values)
        case "derivation_result_parts":
            guard let result = Self.text(values, "result_id") else { return nil }
            return try await resultSource(result, rows: rows)
        case "fact_derivation_bindings":
            guard let resultID = Self.text(values, "result_id"),
                  let factID = Self.text(values, "id"),
                  let source = try await resultSource(resultID, rows: rows),
                  let fact = try await row("kg_facts", "id", factID, rows: rows),
                  Self.text(fact.values, "sourceDrawerID") == source else { return nil }
            return source
        case "kg_fact_canonical_values":
            guard let factID = Self.text(values, "fact_id"),
                  let fact = try await row("kg_facts", "id", factID, rows: rows) else { return nil }
            return Self.text(fact.values, "sourceDrawerID")
        case "derivation_work_claims":
            return Self.text(values, "source_id")
        default: return nil
        }
    }

    func preserveRetractedRow(table: String, values: [String: TypedValue], rows: any RowStore) async throws -> Bool {
        guard (Self.derivedTables.contains(table) || table == "drawers"),
              let id = try await sourceID(table: table, values: values, rows: rows),
              !(try await Self.sourceDrawers(id, rows: rows)).isEmpty else { return false }
        return !(try await permitsOutbound(table: table, values: values, rows: rows))
    }
}
