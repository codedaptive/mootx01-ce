import Foundation

extension ModelCompileAhead {
    final class Pin: @unchecked Sendable {
        let unit: ModelComputeUnit
        let barred: Bool
        let announce: @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void
        private let lock = NSLock()
        private var settled: ModelUnitCompile.Outcome = .compiled

        init(unit: ModelComputeUnit, barred: Bool = false,
             announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void) {
            self.unit = unit
            self.barred = barred
            self.announce = announce
        }

        var outcome: ModelUnitCompile.Outcome {
            get { lock.withLock { settled } }
            set { lock.withLock { settled = newValue } }
        }
    }

    final class MissingCapture: @unchecked Sendable {
        private let lock = NSLock()
        private var noted: [ModelComputeUnit] = []

        var units: [ModelComputeUnit] { lock.withLock { noted } }

        func note(_ unit: ModelComputeUnit) {
            lock.withLock { if !noted.contains(unit) { noted.append(unit) } }
        }
    }

    @TaskLocal static var pin: Pin?
    @TaskLocal static var missingCapture: MissingCapture?

    public static var pinnedUnit: ModelComputeUnit? { pin?.unit }

    public static var isCapturingMissing: Bool { missingCapture != nil }

    public static func noteMissing(_ unit: ModelComputeUnit) {
        missingCapture?.note(unit)
    }

    public static func capturingMissing<T>(
        _ body: () async throws -> T
    ) async rethrows -> (value: T, missing: [ModelComputeUnit]) {
        let box = MissingCapture()
        return (try await $missingCapture.withValue(box, operation: body), box.units)
    }
}
