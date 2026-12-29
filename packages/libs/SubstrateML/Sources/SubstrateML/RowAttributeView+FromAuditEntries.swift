// RowAttributeView+FromAuditEntries.swift
//
// The audit-log factory of `RowAttributeView` (RowAttributeView.swift), with its
// file-private helpers.

import Foundation
import SubstrateTypes

// MARK: - Factory

public extension RowAttributeView {

    /// Build a `RowAttributeView` array from a flat list of
    /// `RowAuditEntry` values.
    ///
    /// Algorithm:
    ///
    /// 1. Build a shared vocabulary of all distinct `fieldPath`
    ///    strings, sorted alphabetically and capped at 64 (the
    ///    6-bit field-index limit of `Item`).
    ///
    /// 2. Group entries by `(tier, rowID)`.
    ///
    /// 3. Within each group, take the LATEST entry per `fieldPath`
    ///    (HLC ordering ascending — last write wins, matching the
    ///    AuditLogFold projection rule).
    ///
    /// 4. Extract attributes from each surviving entry's `value`
    ///    using the rules in the file header. Rows that produce
    ///    zero attributes are dropped.
    ///
    /// The returned array is sorted by `(tier, rowID.uuidString)`.
    ///
    /// - Parameter auditEntries: converted audit log entries (any
    ///   order; from any tier).
    /// - Returns: one `RowAttributeView` per distinct `(tier, rowID)`.
    static func from(auditEntries: [RowAuditEntry]) -> [RowAttributeView] {
        guard !auditEntries.isEmpty else { return [] }

        // Step 1 — build shared fieldPath vocabulary (max 64 entries).
        let vocab = buildVocab(from: auditEntries)

        // Step 2 — group by (tier, rowID).
        var groups: [RowGroupKey: [RowAuditEntry]] = [:]
        for entry in auditEntries {
            let key = RowGroupKey(tier: entry.tier, rowID: entry.rowID)
            groups[key, default: []].append(entry)
        }

        // Steps 3+4 — project each group to a RowAttributeView.
        var views: [RowAttributeView] = []
        views.reserveCapacity(groups.count)

        for (key, entries) in groups {
            let attrs = projectAttributes(from: entries, vocab: vocab)
            guard !attrs.isEmpty else { continue }
            views.append(RowAttributeView(
                rowID: key.rowID,
                tier: key.tier,
                attributes: attrs
            ))
        }

        // Deterministic output order.
        views.sort {
            if $0.tier != $1.tier { return $0.tier < $1.tier }
            return $0.rowID.uuidString < $1.rowID.uuidString
        }
        return views
    }
}

// MARK: - Implementation helpers

private struct RowGroupKey: Hashable {
    let tier: String
    let rowID: UUID
}

/// Build a sorted, capped vocabulary from all fieldPath strings in
/// the entry list. Maximum 64 entries (6-bit field-index limit).
private func buildVocab(from entries: [RowAuditEntry]) -> [String] {
    var seen = Set<String>()
    for e in entries { seen.insert(e.fieldPath) }
    let sorted = seen.sorted()
    return sorted.count > 64 ? Array(sorted.prefix(64)) : sorted
}

/// Select the latest-HLC entry per fieldPath within one row group,
/// then extract attributes.
private func projectAttributes(
    from entries: [RowAuditEntry],
    vocab: [String]
) -> [(field: UInt8, value: UInt8)] {
    // Latest-HLC dedup per fieldPath within this row.
    var latest: [String: RowAuditEntry] = [:]
    for entry in entries {
        if let existing = latest[entry.fieldPath] {
            if existing.hlc < entry.hlc {
                latest[entry.fieldPath] = entry
            }
        } else {
            latest[entry.fieldPath] = entry
        }
    }

    var attrs: [(field: UInt8, value: UInt8)] = []
    for (fieldPath, entry) in latest {
        guard let idx = vocab.firstIndex(of: fieldPath) else { continue }
        let field = UInt8(idx)
        switch entry.value {
        case .bitmap(let v):
            // Each set bit at position p → attribute (field, p).
            var remaining = v
            while remaining != 0 {
                let p = remaining.trailingZeroBitCount
                attrs.append((field: field, value: UInt8(p)))
                remaining &= remaining &- 1
            }
        case .integer(let n):
            // Low byte flows through as the attribute value.
            attrs.append((field: field, value: UInt8(n & 0xFF)))
        case .null:
            break
        }
    }

    return attrs.sorted {
        if $0.field != $1.field { return $0.field < $1.field }
        return $0.value < $1.value
    }
}
