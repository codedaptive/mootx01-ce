#if os(macOS)
import CorpusKit
import ModelRuntimeKit

enum ChildEncoderPlacement {
    static func placement(of status: ModelLoadStatus?) -> ComputePlacement? {
        guard let status, status.state == .running || status.state == .runningLower,
              let unit = status.unit.map(ComputePlacement.Unit.init) else { return nil }
        guard status.state == .runningLower, let reason = status.reason else { return .on(unit) }
        return .fallback(unit, reason: reason)
    }
}
#endif
