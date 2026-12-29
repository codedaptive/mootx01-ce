import Foundation
import GeniusLocusKit

/// The server's recall settings (`recall.effort`, `recall.candidate_pick`;
/// GeniusLocusKit `RecallSettings`), installed on the kit at serve start from
/// the served estate's preferences table, once the estate is open. That
/// estate is also where the kit's `setRecallEffort` / `setCandidatePick` (the
/// MCP tools) persist. A row the read refuses leaves effort low and the pick
/// score and is printed on stderr.
public enum RecallSettingsHost {
    /// Read the estate `handle` names and install its recall settings on `kit`.
    public static func install(on kit: GeniusLocusKit, handle: EstateHandle) async {
        do {
            try await kit.installRecallSettings(for: handle)
        } catch {
            FileHandle.standardError.write(Data("mootx01 recall: \(error); effort low, candidate pick score\n".utf8))
        }
    }
}
