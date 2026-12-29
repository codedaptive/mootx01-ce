import AriaMCP
import Foundation
import ServingLib

/// The session's first duplicate group: its id, first choice id and record
/// ids (newest first).
public func firstDuplicateGroup(_ result: JSONValue) -> (session: UUID, group: UUID, choice: UUID, records: [String])? {
    guard let sc = extractSC(result),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let groups) = session["duplicateGroups"],
          case .object(let group0)? = groups.first,
          case .string(let groupIDStr) = group0["id"],
          case .array(let records) = group0["recordIDs"],
          case .array(let choices) = group0["choices"],
          case .object(let choice0)? = choices.first,
          case .string(let choiceIDStr) = choice0["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let groupID = UUID(uuidString: groupIDStr),
          let choiceID = UUID(uuidString: choiceIDStr)
    else { return nil }
    return (sessionID, groupID, choiceID, records.compactMap { if case .string(let id) = $0 { id } else { nil } })
}
