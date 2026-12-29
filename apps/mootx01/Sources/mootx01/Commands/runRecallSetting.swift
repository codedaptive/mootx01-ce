// runRecallSetting.swift
//
// runRecallSetting: the shared body of `recall-effort` and `candidate-pick`.
//
// The server's two recall settings (GeniusLocusKit `RecallSettings`), rows of
// the estate's preferences table (`EstatePreferenceTable`):
//
//   recall-effort              print the level (`low (default)` when unset)
//   recall-effort <LEVEL>      set low, medium, high or ultra; print `recall_effort <read-back>`
//   candidate-pick             print the pick (`score (default)` when unset)
//   candidate-pick <PICK>      set score or legacy; print `candidate_pick <read-back>`
//
// `--db <value>` selects the estate the way `preference` does. The command
// writes the row only; a running server reads it at its next start (the MCP
// tools `moot_recall_effort_set` / `moot_recall_candidate_pick_set` set a
// running server). A refused value prints the reason on stderr and exits 1,
// before the estate is opened.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

/// Run one recall setting command: check the value, open the estate `db`
/// names, print the output or the refusal on stderr with exit 1.
func runRecallSetting(_ kind: RecallSettingKind, value: String?, db: String?) async throws {
    do {
        if let value {
            switch kind {
            case .effort: _ = try RecallSettings.effort(named: value)
            case .candidatePick: _ = try RecallSettings.candidatePick(named: value)
            }
        }
        let output = try await withOpenEstate(db: db, command: kind == .effort ? "recall-effort" : "candidate-pick") { kit, handle in
            try await recallSettingOutput(kind, value: value, table: try await kit.preferenceTable(for: handle), now: Date())
        }
        print(output)
    } catch let exit as ExitCode {
        throw exit
    } catch {
        let text = "\(error)\n"
        Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
        throw ExitCode.failure
    }
}
