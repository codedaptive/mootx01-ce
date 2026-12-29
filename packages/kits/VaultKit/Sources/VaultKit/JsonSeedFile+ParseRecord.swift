import Foundation
import LocusKit

extension JsonSeedFile {
    static func parseRecord(
        _ element: Any, index: Int, seenIDs: inout Set<String>, now: Date
    ) throws -> JsonSeedRecord {
        guard let object = element as? [String: Any] else {
            throw err("record[\(index)]: must be a JSON object")
        }
        // id first so every later error can name it.
        guard let id = object["id"] as? String, !id.isEmpty else {
            throw err("record[\(index)]: id is missing or empty")
        }
        let at = "record[\(index)] (id \"\(id)\")"

        if let unknown = object.keys.filter({ !recordKeys.contains($0) }).sorted().first {
            throw err("\(at): unknown key \"\(unknown)\" — schema v1.2 record keys are id, content, event_time, wing, room, kind, sensitivity, exportability, subject, capture_date")
        }
        guard !seenIDs.contains(id) else {
            throw err("\(at): duplicate id — ids must be unique within the seed file")
        }
        seenIDs.insert(id)

        guard let content = object["content"] as? String, !content.isEmpty else {
            throw err("\(at): content is missing or empty (I-5: content must be non-empty)")
        }
        guard let eventTimeRaw = object["event_time"] as? String else {
            throw err("\(at): event_time is missing (expected UTC ISO8601, e.g. 2026-01-03T09:00:00Z)")
        }
        guard let eventTime = parseUTCISO8601(eventTimeRaw) else {
            throw err("\(at): event_time is not UTC ISO8601 (\"\(eventTimeRaw)\" — expected the form 2026-01-03T09:00:00Z; offset forms are not accepted)")
        }
        guard let room = object["room"] as? String, !room.isEmpty else {
            throw err("\(at): room is missing or empty")
        }

        var wing: String?
        if object.keys.contains("wing") {
            guard let wingValue = object["wing"] as? String, !wingValue.isEmpty else {
                throw err("\(at): wing is empty (omit it to use the default wing)")
            }
            wing = wingValue
        }

        var kind: ContentKind = .prose
        if object.keys.contains("kind") {
            guard let label = object["kind"] as? String, let parsed = kindLabels[label] else {
                throw err("\(at): unknown kind \"\(stringOrType(object["kind"]))\" (valid: prose, code, transcript, list, structuredJSON, imageCaption)")
            }
            kind = parsed
        }

        var sensitivity: AdjectiveSensitivity = .normal
        if object.keys.contains("sensitivity") {
            guard let label = object["sensitivity"] as? String,
                  let parsed = DrawerMapping.sensitivity(fromLabel: label) else {
                throw err("\(at): unknown sensitivity \"\(stringOrType(object["sensitivity"]))\" (valid: normal, elevated, restricted, secret)")
            }
            sensitivity = parsed
        }

        var exportability: AdjectiveExportability = .private_
        if object.keys.contains("exportability") {
            guard let label = object["exportability"] as? String,
                  let parsed = DrawerMapping.exportability(fromLabel: label) else {
                throw err("\(at): unknown exportability \"\(stringOrType(object["exportability"]))\" (valid: private, public)")
            }
            exportability = parsed
        }

        // Schema v1.1 — optional subject field. When present: validated by
        // SubjectRegister's full trimmed-single-line rule (non-empty, single
        // line, trimmed, ≤120 chars, no narrative-frame prefix). A crafted
        // multiline subject would render verbatim in MCP recall output as
        // trusted compact text — reject at parse time, not write time.
        // A non-string value is rejected first, then an empty string; the
        // error for anything else names the first violation SubjectRegister
        // reports, in its fixed order (untrimmed, multiline, too long,
        // narrative frame), the same message the Rust port gives.
        // Absent → nil (subject-debt candidate for AI backfill).
        var subject: String?
        if object.keys.contains("subject") {
            guard let subjectValue = object["subject"] as? String else {
                throw err("\(at): subject is not a string")
            }
            guard !subjectValue.isEmpty else {
                throw err("\(at): subject is empty (omit it or provide a non-empty string ≤ \(DrawerStore.subjectLengthContract) chars)")
            }
            for violation in SubjectRegister.violations(subjectValue) {
                switch violation {
                case .tooLong(let count):
                    throw err("\(at): subject exceeds the \(DrawerStore.subjectLengthContract)-character contract (\(count) chars)")
                case .multiline:
                    throw err("\(at): subject must be a single line (no embedded newlines)")
                case .untrimmed:
                    throw err("\(at): subject has leading or trailing whitespace")
                case .narrativeFrame(let prefix):
                    throw err("\(at): subject starts with a narrative-frame prefix (\"\(prefix)\")")
                case .empty:
                    throw err("\(at): subject is empty (omit it or provide a non-empty string ≤ \(DrawerStore.subjectLengthContract) chars)")
                }
            }
            subject = subjectValue
        }

        // Schema v1.2 — optional per-record capture timestamp. When
        // present, this record's filedAt (and the HLC physical time
        // derived from it) equals captureDate rather than the caller's
        // batch instant. Absent → nil; captureBatch uses the caller's now.
        // Validation mirrors event_time: UTC ISO8601 only; offset forms are rejected.
        var captureDate: Date?
        if object.keys.contains("capture_date") {
            guard let captureDateRaw = object["capture_date"] as? String else {
                throw err("\(at): capture_date is not a string (expected UTC ISO8601, e.g. 2026-01-15T10:00:00Z)")
            }
            guard let parsed = parseUTCISO8601(captureDateRaw) else {
                throw err("\(at): capture_date is not UTC ISO8601 (\"\(captureDateRaw)\" — expected the form 2026-01-15T10:00:00Z; offset forms are not accepted)")
            }
            // Future-skew gate: capture_date becomes filedAt and the HLC physical
            // time, and HLCGenerator advances its clock to any FUTURE value it is
            // handed. One far-future seed row would poison every later write's HLC
            // and the audit timeline. Historical dates are the feature (real corpora
            // carry their real capture instants) and pass untouched; only dates beyond
            // now + 24h (zone and skew allowance) are rejected. Rejected, not clamped,
            // so the stored capture instant is always the one the seed declared. Runs
            // in total validation so the zero-partial-write contract holds.
            if parsed.timeIntervalSince(now) > 24 * 3600 {
                throw err("\(at): capture_date \"\(captureDateRaw)\" is more than 24h in the future — a future capture instant would poison the estate's HLC clock; use the real capture time or omit the key")
            }
            captureDate = parsed
        }

        // Invariant I-22 (SUBSTRATE_MATHEMATICS §13): a secret row can never be public. The storage
        // gate refuses this combination on every write, so it MUST be rejected here in
        // total validation — otherwise a multi-window seed could commit earlier windows
        // before the gate's refusal, breaking the zero-partial-write contract. Rejected,
        // not clamped: silent mutation of a seed's declared adjectives is the same
        // determinism hazard as silent dedup.
        if sensitivity == .secret && exportability == .public_ {
            throw err("\(at): exportability \"public\" is not allowed with sensitivity \"secret\" (invariant I-22)")
        }

        return JsonSeedRecord(
            id: id, content: content, eventTime: eventTime, wing: wing,
            room: room, kind: kind, sensitivity: sensitivity,
            exportability: exportability, subject: subject,
            captureDate: captureDate)
    }
}
