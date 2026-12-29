import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - Control lines (§11.3)

    /// The degradation control line: `retrieval: degraded — <stage>[, <stage>…]`.
    /// Stage names are the recall director's own (`GLKRecallResult.degradedStages`),
    /// in the order recorded, so the same text names the same cause on both ports.
    static func degradedLine(_ stages: [String]) -> String {
        "retrieval: degraded — " + stages.joined(separator: ", ")
    }

    /// Emit the deviation-only trailing control lines in the absolute fixed
    /// order: discrimination → temporal|walk → degradation → tie note → hint.
    static func controlLines(for signals: ControlSignals) -> [String] {
        var lines: [String] = []
        // 1. Discrimination (deviation-only: only low/medium render).
        if let disc = signals.discrimination {
            switch disc {
            case "low":
                lines.append("discrimination: low — top results within epsilon.")
            case "medium":
                lines.append("discrimination: medium — partial separation.")
            default:
                break   // "high" or unknown: no line
            }
        }
        // 2. Tool-specific narration: temporal XOR walk (at most one).
        if let narration = signals.temporalNarration {
            lines.append(narration)
        } else if let stage = signals.walkStage {
            let stopped = (signals.walkStoppedEarly ?? false) ? "yes" : "no"
            lines.append("walk: stage=\(stage) stoppedEarly=\(stopped)")
        }
        // 3. Degradation.
        if !signals.degradedStages.isEmpty {
            lines.append(degradedLine(signals.degradedStages))
        }
        // 4. Non-determinate tie note.
        if signals.tieNote {
            lines.append(
                "note: additional results share this score on a non-deterministic tie; refine the query")
        }
        // 5. Coaching hint.
        if let hint = signals.hint {
            lines.append("hint: \(hint)")
        }
        return lines
    }
}
