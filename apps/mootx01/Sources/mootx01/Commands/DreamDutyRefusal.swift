// DreamDutyRefusal.swift

#if os(macOS)
import GeniusLocusKit

/// The HLC refused a dream duty's stamp; it passes up out of `DreamCommand.run()` and the command exits 1.
struct DreamDutyRefusal: Error, Equatable, CustomStringConvertible {
    let duty: DutyKind

    var description: String {
        "mootx01 dream: \(duty.rawValue) duty refused: \(GeniusLocusKitError.counterExhausted)"
    }
}
#endif
