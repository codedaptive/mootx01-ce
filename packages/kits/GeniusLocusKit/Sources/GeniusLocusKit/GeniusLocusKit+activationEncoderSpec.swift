// GeniusLocusKit+activationEncoderSpec.swift

import CorpusKit
import LocusKit

extension GeniusLocusKit {

    /// The spec of `handle`'s active `encoder_models` row
    /// (`activeEncoderModelRecord(for:)`), or `nil` when activation stops
    /// here. No active row: `nil`, and the lane-off line "no active encoder
    /// recorded" (`logEncoderLaneOff`, once per open). A handle not in the
    /// estate registry (`GeniusLocusKitError.estateNotOpen`): `nil` with no log, since
    /// there is no open to hold the lane-off record for and recording it
    /// would leak the handle past its close. Any other read failure: `nil`,
    /// and the lane-off line naming the error. A close, or a close and reopen,
    /// during the read logs nothing.
    func activationEncoderSpec(for handle: EstateHandle) async -> EncoderModelSpec? {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        do {
            guard let row = try await activeEncoderModelRecord(for: handle) else {
                logEncoderLaneOff(handle, since: openGeneration, reason: "no active encoder recorded; no span encoder registered and nothing encoded")
                return nil
            }
            return EncoderModelSpec(row: row)
        } catch GeniusLocusKitError.estateNotOpen {
            return nil
        } catch {
            logEncoderLaneOff(handle, since: openGeneration, reason: "active encoder record unreadable (\(String(describing: error))); no span encoder registered and nothing encoded")
            return nil
        }
    }
}
