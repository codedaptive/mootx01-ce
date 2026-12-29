// GeneratedExpression.swift
//
// The structured expression algebra behind GeneratedColumn
// (GeneratedColumn.swift says why it is structured, not SQL text).

import Foundation
import SubstrateTypes

/// Structured integer expression over row columns. Covers the
/// bit-field algebra the GeniusLocus substrate needs: masking,
/// field extraction via shift-then-mask, and presence tests. The
/// expression evaluates to an `Int64` (booleans are 0 or 1) so a
/// single evaluator and a single SQL renderer serve every backend.
public indirect enum GeneratedExpression: Sendable, Equatable {
    /// Reference another column in the same row. The referenced
    /// column must hold an integer-family value (`.int`, `.bitmap`,
    /// `.bool`, or `.hlc`); other types evaluate to 0.
    case column(String)
    /// A constant. Masks like `0x3F` and shift results live here.
    case literal(Int64)
    /// Bitwise AND.
    case bitAnd(GeneratedExpression, GeneratedExpression)
    /// Bitwise OR.
    case bitOr(GeneratedExpression, GeneratedExpression)
    /// Bitwise XOR.
    case bitXor(GeneratedExpression, GeneratedExpression)
    /// Logical right shift by a fixed bit count.
    case shiftRight(GeneratedExpression, UInt8)
    /// Left shift by a fixed bit count.
    case shiftLeft(GeneratedExpression, UInt8)
    /// Equality test. Evaluates to 1 when equal, 0 otherwise.
    case equal(GeneratedExpression, GeneratedExpression)
    /// Inequality test. Evaluates to 1 when not equal, 0 otherwise.
    case notEqual(GeneratedExpression, GeneratedExpression)

    /// Render to SQL text. SQLite and PostgreSQL share identical
    /// syntax for integer bit operators (`&`, `|`, `<<`, `>>`) and
    /// double-quoted identifiers (`SQLQuoting.identifier`), so one renderer
    /// serves both.
    /// Equality is rendered through CASE so the result is an
    /// integer 0/1 on both backends rather than a native boolean
    /// (PostgreSQL's `=` yields BOOLEAN; SQLite's yields 0/1).
    public func renderSQL() -> String {
        switch self {
        case .column(let name):
            return SQLQuoting.identifier(name)
        case .literal(let value):
            return String(value)
        case .bitAnd(let lhs, let rhs):
            return "(\(lhs.renderSQL()) & \(rhs.renderSQL()))"
        case .bitOr(let lhs, let rhs):
            return "(\(lhs.renderSQL()) | \(rhs.renderSQL()))"
        case .bitXor(let lhs, let rhs):
            // SQLite lacks a binary XOR operator; both backends can
            // express it as (a | b) - (a & b). PostgreSQL also
            // accepts that form, so the rendering stays shared.
            let a = lhs.renderSQL()
            let b = rhs.renderSQL()
            return "((\(a) | \(b)) - (\(a) & \(b)))"
        case .shiftRight(let expr, let bits):
            return "(\(expr.renderSQL()) >> \(bits))"
        case .shiftLeft(let expr, let bits):
            return "(\(expr.renderSQL()) << \(bits))"
        case .equal(let lhs, let rhs):
            return "(CASE WHEN \(lhs.renderSQL()) = \(rhs.renderSQL()) THEN 1 ELSE 0 END)"
        case .notEqual(let lhs, let rhs):
            return "(CASE WHEN \(lhs.renderSQL()) <> \(rhs.renderSQL()) THEN 1 ELSE 0 END)"
        }
    }

    /// Evaluate against a row for the InMemory backend. Returns the
    /// integer result; the caller wraps it in the GeneratedColumn's
    /// declared TypedValue case.
    public func evaluate(_ row: [String: TypedValue]) -> Int64 {
        switch self {
        case .column(let name):
            return GeneratedExpression.integerValue(row[name])
        case .literal(let value):
            return value
        case .bitAnd(let lhs, let rhs):
            return lhs.evaluate(row) & rhs.evaluate(row)
        case .bitOr(let lhs, let rhs):
            return lhs.evaluate(row) | rhs.evaluate(row)
        case .bitXor(let lhs, let rhs):
            return lhs.evaluate(row) ^ rhs.evaluate(row)
        case .shiftRight(let expr, let bits):
            // Logical shift over the bit pattern, matching SQLite
            // and PostgreSQL semantics for non-negative operands.
            return Int64(bitPattern: UInt64(bitPattern: expr.evaluate(row)) >> UInt64(bits))
        case .shiftLeft(let expr, let bits):
            return Int64(bitPattern: UInt64(bitPattern: expr.evaluate(row)) << UInt64(bits))
        case .equal(let lhs, let rhs):
            return lhs.evaluate(row) == rhs.evaluate(row) ? 1 : 0
        case .notEqual(let lhs, let rhs):
            return lhs.evaluate(row) != rhs.evaluate(row) ? 1 : 0
        }
    }

    /// Extract an integer from an integer-family TypedValue. Other
    /// cases and absent columns return 0 (the InMemory evaluator's
    /// sentinel for a missing or non-integer bitmap column).
    static func integerValue(_ value: TypedValue?) -> Int64 {
        switch value {
        case .int(let i), .bitmap(let i): return i
        case .bool(let b): return b ? 1 : 0
        case .hlc(let h): return Int64(bitPattern: h.packed)
        default: return 0
        }
    }
}
