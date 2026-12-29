import Foundation
import FactExtractionKit

/// The answers a prefetch keeps, by each stage's exact inputs. Kept only
/// between `begin()` and `end()`; outside them nothing is kept and every
/// lookup misses. Bounded by one batch's work.
final class SelectedStageMemo: @unchecked Sendable {
    private let lock = NSLock()
    private var active = false
    // Keyed by UTF-8 bytes: `String` keys compare by canonical equivalence, so two
    // differently normalised texts would share an answer.
    // Each answer keeps the seconds its model call took, so the extraction
    // that reads it reports the call's time (`FactExtractionObservation`).
    private var passes: [Data: (value: FactSelectorPass, seconds: Double)] = [:]
    private var generations: [Data: (raw: String?, seconds: Double)] = [:]
    private var scores: [Data: (value: FactJudgment, seconds: Double)] = [:]

    func begin() { lock.withLock { active = true; passes = [:]; generations = [:]; scores = [:] } }
    func end() { lock.withLock { active = false; passes = [:]; generations = [:]; scores = [:] } }

    /// A pass's key: the pass and the record's length-prefixed span texts.
    private static func passKey(_ pass: Int, _ record: String) -> Data { Data((String(pass) + ":" + record).utf8) }
    func pass(_ pass: Int, record: String) -> (value: FactSelectorPass, seconds: Double)? { lock.withLock { passes[Self.passKey(pass, record)] } }
    func generation(_ key: String) -> (raw: String?, seconds: Double)? { lock.withLock { generations[Data(key.utf8)] } }
    func score(_ key: String) -> (value: FactJudgment, seconds: Double)? { lock.withLock { scores[Data(key.utf8)] } }

    func keep(_ value: FactSelectorPass, seconds: Double, pass: Int, record: String) {
        lock.withLock { if active { passes[Self.passKey(pass, record)] = (value, seconds) } }
    }
    func keep(_ value: String?, seconds: Double, for key: String) { lock.withLock { if active { generations[Data(key.utf8)] = (value, seconds) } } }
    func keep(_ value: FactJudgment, seconds: Double, for key: String) { lock.withLock { if active { scores[Data(key.utf8)] = (value, seconds) } } }

    /// A judge verdict's key: the candidate the judge sees and its span, as
    /// sorted-key JSON (the judge runtime's request text), then the source's
    /// access posture, which decides whether the Jev judge may see it; nil
    /// when it cannot be encoded, so that verdict is never kept or shared.
    static func scoreKey(payload: FactTemplatePayload, spanText: String, source: FactSourceAccess) -> String? {
        let body = FactJudgeRuntime.Payload(template: payload.template, variant: payload.variant,
                                            fields: payload.fields, spanText: spanText)
        let encoder = JSONEncoder(); encoder.outputFormatting = [.sortedKeys]
        return (try? encoder.encode(body)).map {
            String(decoding: $0, as: UTF8.self) + "\u{0}\(source.sensitivity)\u{0}\(source.exportability)\u{0}\(source.vaultClass)"
        }
    }
}
