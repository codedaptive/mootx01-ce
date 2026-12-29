// EncoderComputeUnits.swift — GeniusLocusKit
//
// The compute unit each encoder lane asks for: an operator opt-out from the
// Neural Engine (Bob's rule: every Core AI encoder runs on the engine), read
// from the estate settings `config.json`:
//
//     "encoder": { "compute_unit": "neural-engine", "bulk_compute_unit": "gpu" }
//
// - `compute_unit` governs the recall lane: query encoding in every recall
//   and the applied rerank's pair scoring.
// - `bulk_compute_unit` governs the bulk lanes: the span-encode duty (span
//   and fact vectors), the fact-vector pass the import tails run, the
//   `--backfill-only` span encoder, and whole-pool cross scoring under the
//   developer signal log.
//
// Both default to `neural-engine`, and values are `neural-engine`, `gpu` or
// `cpu` (the wire's spelling, `ComputePlacement.Unit`). While the two match,
// the bulk lanes use the recall lane's encoder and no second program is
// loaded. When an operator sets a different `bulk_compute_unit` (a benchmark
// that wants the engine free for other Apple Intelligence clients, a user
// whose dictation fails while an import runs), the bulk lane builds its own
// encoder on first use and holds it until close. A unit the port
// cannot honour falls back in the order neural-engine, gpu, cpu, and the
// placement report says so.
//
// The read follows the fact-extraction settings: the file must be
// well formed (`FactJSONKeys.wellFormed`), parse, repeat no key
// (`FactJSONKeys.hasDuplicate`) and be an object; `encoder` must be an
// object; each key is a string naming a unit. Anything else is refused with
// the key named, and the caller keeps the engine for both lanes and reports
// the refusal. A missing file, section or key is the default.
//

import CorpusKit
import FactExtractionKit
import Foundation


/// The compute unit each encoder lane asks for (the estate's `encoder`
/// settings).
public struct EncoderComputeUnits: Sendable, Equatable {
    /// The settings section.
    public static let section = "encoder"
    /// The recall lane's key.
    public static let computeUnitKey = "compute_unit"
    /// The bulk lanes' key.
    public static let bulkComputeUnitKey = "bulk_compute_unit"

    /// The recall lane's unit.
    public let compute: ComputePlacement.Unit
    /// The bulk lanes' unit.
    public let bulk: ComputePlacement.Unit

    /// Both lanes on the Neural Engine: the setting's default.
    public static let `default` = EncoderComputeUnits(compute: .neuralEngine, bulk: .neuralEngine)

    /// The two units.
    public init(compute: ComputePlacement.Unit, bulk: ComputePlacement.Unit) {
        self.compute = compute
        self.bulk = bulk
    }

    /// The unit `lane` asks for.
    public func unit(for lane: EncoderLane) -> ComputePlacement.Unit {
        lane == .recall ? compute : bulk
    }

    /// Whether the bulk lanes use the recall lane's encoder: the two units
    /// match, so one program serves both.
    public var sharesOneEncoder: Bool { compute == bulk }

    /// A refused `encoder` setting, carrying the message to print.
    public struct Refusal: Error, Equatable, CustomStringConvertible {
        /// The refusal, naming the key.
        public let description: String
    }

    /// The units in `settingsDirectory/config.json`; the default when the
    /// file, the section or a key is missing.
    ///
    /// - Throws: `Refusal` for an unreadable file, text that is not a well
    ///   formed JSON object or repeats a key, an `encoder` that is not an
    ///   object, or a value that is not a unit name.
    public static func read(settingsDirectory: URL) throws -> EncoderComputeUnits {
        let config = settingsDirectory.appendingPathComponent("config.json")
        guard FileManager.default.fileExists(atPath: config.path) else { return .default }
        guard let data = try? Data(contentsOf: config) else {
            throw Refusal(description: "encoder configuration is unreadable")
        }
        return try parse(configData: data)
    }

    /// The units in the settings text `data` (a whole `config.json`).
    ///
    /// - Throws: `Refusal`, as `read(settingsDirectory:)`.
    public static func parse(configData data: Data) throws -> EncoderComputeUnits {
        // Well formed and parsed before the repeat check, so text that a JSON parser
        // would read differently, or not at all, is refused as such.
        guard FactJSONKeys.wellFormed(data),
              let parsed = try? JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed) else {
            throw Refusal(description: "encoder configuration must be an object")
        }
        guard !FactJSONKeys.hasDuplicate(data) else {
            throw Refusal(description: "encoder configuration repeats a key")
        }
        guard let root = parsed as? [String: Any] else {
            throw Refusal(description: "encoder configuration must be an object")
        }
        guard let rawSection = root[section] else { return .default }
        guard let encoder = rawSection as? [String: Any] else {
            throw Refusal(description: "encoder configuration must be an object")
        }
        func unit(_ key: String) throws -> ComputePlacement.Unit {
            guard let raw = encoder[key] else { return .neuralEngine }
            guard let text = raw as? String, let unit = ComputePlacement.Unit(rawValue: text) else {
                throw Refusal(description: "encoder.\(key) must be neural-engine, gpu or cpu")
            }
            return unit
        }
        return EncoderComputeUnits(compute: try unit(computeUnitKey), bulk: try unit(bulkComputeUnitKey))
    }
}
